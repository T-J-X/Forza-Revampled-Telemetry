//! Rattrapante Sector (`ClusterTheme::RattrapanteSector`), catalog row 36.
//! Hypercar category, Classic Analog family, cockpit and hood. Board v4.1
//! (`D:\FH6\dashes\rattrapante_sector\boards\v4.1\`).
//!
//! A split-seconds chronograph sector: two lance hands turn about a pivot hidden 640 px under the
//! cockpit anchor (644 under the hood's) over a ±55° fan. Idle sits at −55° (at −48.75° in the hood,
//! where the hand still shows there), the live shift point at 12 o'clock and the limiter at +20°
//! (`geom::Scale`), so the shift index is always straight up. Through the bounces of a held limiter
//! both hands rest at the highest point they reached on it (`motion`).
//! The chapter track carries the revs: a cream build-up fill from 0.9 × the shift point, the amber
//! shift fill, the steady red sector on the limiter, and the double baton's inlay at 12 o'clock,
//! dark until the limiter and the dash's only flash, in the driver's limiter style (`lights`).
//!
//! On an upshift the clamp shuts on the split-seconds wheel and the blued split hand stands at the
//! angle of the frame before the gear edge, whatever the dial does under it. The coach band fills
//! from it to the shift point of the gear that was left, by band (go ±100, caution ±300, warning
//! beyond), a shot lands in the group, and after 1.2 s the jaws open and the hand flies back onto the
//! main hand (`catchup`). The hand and the wheel are one piece, so the wheel's teeth and pins turn
//! with it (`motion`).
//!
//! Hardware is rendered (recipe `tools/asset-forge/src/recipes/rattrapante_sector.rs`) and lit by
//! one virtual light (`art`): the titanium rail, the satin flange, the rose-gold batons and hands,
//! the sapphire and its setting, and in the cockpit the movement and the black glass case round it
//! all (off in the OSD, a black pane stands there). The lamps throw their light on it from pictures of
//! their own. Every part has a vector fallback.
//!
//! The print is one paint at one constant level. Over a lit stretch of the track it stands dark
//! against the light. The driver's Face light turns the print and the still metal down together, and
//! the driver's own display font takes the place of every numeral's.
//!
//! Telemetry read: `rpm` (hands, wheel, track light, stages, catch-up), `max_rpm` and `idle_rpm`
//! (the scale), `gear` (lens, captures), `speed` (digits, ratio learning), `throttle` (a lift lets the
//! hands go from the limiter), `g_lat`/`g_long` (the light; no capture over 3 g), `clutch` (ratio
//! learning).

mod art;
mod catchup;
mod geom;
mod lights;
mod motion;
mod tiles;

use crate::common::face_light::{self, FaceLight};
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::SpeedReadout;
use crate::housing;
use art::{Art, Key, Pose, Turned};
use catchup::{band, Band, CatchUp, ShotRing, CAUTION_RPM, GO_RPM};
use fh6_core::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::text::{ATLAS_EM, TABULAR_CELL_EM};
use fh6_kit::{
    vec2, Align, Cap, Cluster, Color, FontId, FontRole, Fonts, FrameInput, Gear, Glow, Gradient, History, ImagePaint,
    Layout, Logo, Painter, Palette, Rect, Shape, SpeedUnit, Spring, Stroke, TextStyle, VAlign, Vec2, View,
    MIN_LIMITER_RPM,
};
use geom::{case, kit_angle, mech, Geom, Metrics, Scale, FAN_DEG, LIMIT_DEG, RAIL_DEG};
use lights::{Lights, Stage, BUILD_FROM, SHIFT_ON_LIMITER};
use motion::{Jaws, KeyLight, MainHand, ScaleTurn, Wheel, RESUME_DT};
use tiles::Tiles;

/// Numerals and gear strings, without allocation.
const NUMERALS: [&str; 26] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
    "21", "22", "23", "24", "25",
];
/// The most revs the scale marks (rpm): what the numerals go up to.
const MARKED_RPM: f32 = 1000.0 * (NUMERALS.len() - 1) as f32;
/// Level of the cream build-up fill (linear), under the shift lamp's luminance.
const BUILD_LEVEL: f32 = 0.58;
/// The halo of the limiter's lamp on the black dial: its share of the lamp's light at the track's edge,
/// and how fast it dies away (px). Board v4.1 draws a blur of 6 px at 0.22: from 2 px out this keeps to
/// it within 0.005. The other lamps have none there.
const HALO: [f32; 2] = [0.085, 4.8];
/// How a lamp shines into the enamel beside its ends: how far (px), and the share of its light right at
/// the end. It is board v4.1's blur of 6 px at 0.22.
const END_GLOW: [f32; 2] = [14.0, 0.11];
/// The print's one level (relative luminance): numerals, unit, railway and the car's logo, as white
/// print stands on the dials of references 06 and 09 (Lead · Design's terms of 2026-12-22 for a part
/// that copies a photo).
const PRINT: f32 = 0.62;
/// The print over a lit stretch of the track, dark against the light behind it.
const PRINT_OVER_LIGHT: f32 = 0.06;
/// The still metal as rendered: the highest 95th percentile and the brightest highlight of any part
/// (`the_metal_is_as_bright_as_measured`). One factor turns all of it down, so the parts keep their
/// order.
const METAL: [f32; 2] = [0.590, 0.639];
/// How much of the caution amber the white of the print and the figures holds.
const WARMTH: f32 = 0.12;
/// The main hand's lance widens from this fraction of its length to this one (the recipe's
/// `main_hand`).
const LANCE: [f32; 2] = [0.66, 0.9];
/// How far the main hand and the split hand throw their shadows on the dial (px), and the split hand
/// its own on the main hand close under it: 1.28 px for each px of height, as the recipe's `scene` has
/// them stand where they are widest.
const HAND_THROW: [f32; 2] = [16.0, 23.0];
/// See [`HAND_THROW`].
const NEAR_THROW: f32 = 3.0;
/// How much further a shadow falls on the movement, 11 px under the dial, and how far from the pivot the
/// dial's opening begins (px).
const DEEPER: f32 = 14.0;
/// See [`DEEPER`].
const OPENING: f32 = 497.0;
/// How much wider than the split hand's frame the picture of its long shadow is on each side (px): the
/// hand is nearly as wide as its frame, and its shadow blurs on past it.
const SPLIT_SHADOW_PAD: f32 = 4.0;
/// Air between the tabular speed digits (em).
const DIGIT_AIR: f32 = 0.035;
/// A thousand within this angle of 12 o'clock gives way to the double baton. A shift just before the
/// point parks the blue hand in the double baton's gap, and that picture needs a full baton's width
/// free on both sides.
const TWELVE_KEEP_OUT_DEG: f32 = 2.4;
/// Keyline offset round the gear (local px).
const GEAR_KEYLINE: f32 = 2.0;
/// Under the gear's setting the hands lie in its shade: this much of their light is gone, so that
/// they stay behind the figure. The sapphire over them is clear glass (docs/specs/optics.md).
const SETTING_SHADE: f32 = 0.5;
/// Driving that fills the shift counter in a review still (s).
const SHOTS_S: f32 = 40.0;
/// The scale's unit, letter by letter ([`RattrapanteSector::draw_unit_of_scale`]).
const UNIT_OF_SCALE: [&str; 10] = ["R", "P", "M", " ", "×", " ", "1", "0", "0", "0"];

/// The colour of the shift state: the board's amber, the caution role, on every car. A brand's own
/// flash never reaches it (Lead · Design's general rule F, 2026-12-22): white, the family's too, reads
/// as the limiter's white-hot piece, and red as an alarm.
fn shift_color(pal: &Palette) -> Color {
    pal.roles.caution
}

/// The white of the print and the figures.
fn warm_ink(pal: &Palette) -> Color {
    pal.roles.ink.lerp(pal.roles.caution, WARMTH)
}

/// A lamp at `level`: darker down to what it keeps on the limiter, and gone from there.
fn lamp(color: Color, level: f32) -> Color {
    color.intensity(level).fade(cover(level))
}

/// How much of the dial under it a lamp at `level` covers.
fn cover(level: f32) -> f32 {
    (level / SHIFT_ON_LIMITER).clamp(0.0, 1.0)
}

/// How far a lamp covers the print at dial angle `a`: the print turns dark against its light, and comes
/// back as the lamp goes out.
fn covered(lit: &[Option<Lit>; 3], a: f32) -> f32 {
    let over = lit.iter().flatten().filter(|l| a > l.from - 0.02 && a < l.to + 0.02);
    over.map(|l| l.cover).fold(0.0, f32::max)
}

/// A lit stretch of the track: where it runs (dial degrees), and its colour at both ends.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Lit {
    from: f32,
    to: f32,
    ends: [Color; 2],
    /// How much of the dial under it the lamp covers: 1 but while it goes out.
    cover: f32,
    /// True for the one lamp with a [`HALO`].
    halo: bool,
}

/// A face of numerals, and how wide its figures are.
#[derive(Debug, Clone, Copy)]
struct Face {
    font: FontId,
    metrics: Metrics,
}

impl Face {
    fn new(fonts: &Fonts, font: FontId) -> Self {
        const EM: f32 = 100.0;
        let cap = fonts.cap_ratio(font);
        let style = TextStyle::new(font, cap * EM);
        Self {
            font,
            metrics: Metrics {
                width: std::array::from_fn(|d| fonts.measure(NUMERALS[d], &style).width / EM),
                cap,
            },
        }
    }

    /// The tracking that closes the kit's fixed digit cell onto the widest digit plus [`DIGIT_AIR`]: a
    /// condensed face's figures would otherwise stand far apart ("1 1 8").
    fn digit_tracking(&self) -> f32 {
        self.metrics.widest() * self.metrics.cap + DIGIT_AIR - TABULAR_CELL_EM
    }

    /// What brings a row of these figures, `cap` px high and centred by [`Painter::number`], onto its
    /// axis (px): the kit centres the row of cells, but each figure in a cell without its tracking.
    fn onto_axis(&self, cap: f32) -> f32 {
        0.5 * self.digit_tracking() * cap / self.metrics.cap
    }
}

/// The faces of the numerals: the dash's own, or the driver's display font in the place of all three.
#[derive(Debug, Clone, Copy)]
struct Numerals {
    /// On the scale (Jost 800, the Hypercar set's dial numeral in its heavy cut).
    dial: Face,
    /// The gear under the sapphire (Saira Condensed 800).
    gear: Face,
    /// The tabular speed (Saira Condensed 600).
    speed: Face,
}

/// The faces, resolved once.
#[derive(Debug, Clone, Copy)]
struct Faces {
    own: Numerals,
    /// The wordmark face for the logo zone.
    wide: FontId,
    /// The display role seen at load: a different one in the frame is the driver's font.
    role_display: FontId,
}

/// Rattrapante Sector.
#[derive(Debug, Clone)]
pub struct RattrapanteSector {
    art: Art,
    faces: Faces,
    /// The display font the driver has chosen.
    driver_font: Option<FontId>,
    view: View,
    /// The scale as drawn: it turns to a new shift point, and everything on it turns with it.
    turn: ScaleTurn,
    scale: Scale,
    car: i32,
    race_on: bool,
    fresh: bool,
    hand: MainHand,
    catchup: CatchUp,
    /// The angles both hands show this frame (degrees): the wheel, the shadows and the light on the
    /// track all read them.
    main_deg: f32,
    split_deg: f32,
    split: Wheel,
    light: KeyLight,
    lights: Lights,
    face: FaceLight,
    /// Whether the dash draws its own case: in the cockpit, unless the driver has turned it off.
    housed: bool,
    /// The clamp's arms on the split-seconds wheel.
    jaws: Jaws,
    /// The column wheel's turn (degrees).
    column: Spring,
    column_wheel: Wheel,
    speed: SpeedReadout,
    unit: SpeedUnit,
    gear: Gear,
    logo: Logo,
}

impl RattrapanteSector {
    /// Builds the cluster: the rendered hardware, the faces and the springs.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let art = Art::load(setup);
        let t = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let mut face = |family: &str, weight: u16, or: FontId| {
            let font = setup.fonts.find(family, weight, false).unwrap_or(or);
            // A face gives its true widths only once its glyphs are made.
            setup.fonts.ensure_preloaded(font);
            Face::new(setup.fonts, font)
        };
        let faces = Faces {
            own: Numerals {
                dial: face("Jost", 800, text),
                gear: face("Saira Condensed", 800, display),
                speed: face("Saira Condensed", 600, display),
            },
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        let scale = Scale::default();
        Self {
            art,
            faces,
            driver_font: None,
            view: View::Cockpit,
            turn: ScaleTurn::new(scale),
            scale,
            car: 0,
            race_on: false,
            fresh: true,
            hand: MainHand::new(t.springs.needle),
            catchup: CatchUp::new(t.springs.snap),
            main_deg: -FAN_DEG,
            split_deg: -FAN_DEG,
            split: Wheel::new(mech::PITCH_DEG, mech::PITCH_DEG),
            light: KeyLight::new(t),
            lights: Lights::new(t.rev_stages.hysteresis_rpm),
            face: FaceLight::Real,
            housed: false,
            jaws: Jaws::new(t.springs.snap),
            column: Spring::new(t.springs.snap, 0.0),
            column_wheel: Wheel::new(mech::COLUMN_PERIOD_DEG, mech::COLUMN_PERIOD_DEG),
            speed: SpeedReadout::new(),
            unit: SpeedUnit::default(),
            gear: Gear::Neutral,
            logo: Logo::default(),
        }
    }

    /// The faces of this frame's numerals. The driver's font is measured on the frame.
    fn numerals(&self, fonts: &Fonts) -> Numerals {
        self.driver_font.map_or(self.faces.own, |font| {
            let face = Face::new(fonts, font);
            Numerals {
                dial: face,
                gear: face,
                speed: face,
            }
        })
    }

    /// Where the column wheel stands: one step at each capture and one at each catch-up.
    fn column_target(&self) -> f32 {
        self.catchup.steps() as f32 * mech::COLUMN_STEP_DEG
    }

    fn geom(&self) -> &'static Geom {
        Geom::of(self.view)
    }

    /// The double baton's inlay as drawn: all but black until the limiter, then the dash's one flash.
    fn inlay(&self, pal: &Palette) -> Color {
        pal.roles.ink.intensity(0.02).lerp(pal.roles.ink, self.lights.inlay())
    }
}

/// `style` with every edge of its glyphs moved out by `px`, for a keyline under them. A weight of 1
/// moves an edge by two texels of the kit's glyph atlas.
fn outlined(p: &Painter<'_>, style: TextStyle, px: f32) -> TextStyle {
    let texel = p.measure("0", &style).em.max(1.0) / ATLAS_EM;
    TextStyle {
        weight: style.weight + px / (2.0 * texel),
        ..style
    }
}

impl RattrapanteSector {
    /// The light on what stands still, turned down with the driver's Face light.
    fn still_key(&self) -> Key {
        Key {
            deg: self.light.deg(),
            level: face_light::metal(self.face, METAL[0], METAL[1]),
        }
    }

    /// The light on the hands: as the car's own at every Face light.
    fn hand_key(&self) -> Key {
        Key {
            deg: self.light.deg(),
            level: 1.0,
        }
    }

    /// The print's colour: one paint at one level, for every mark that never changes.
    fn print(&self, pal: &Palette) -> Color {
        let warm = warm_ink(pal);
        warm.intensity(face_light::print(self.face, PRINT) / warm.luminance().max(0.05))
    }

    /// The plate: the dial and all that stands still on it and, in the cockpit, in its opening, the
    /// movement's main plate and the split-seconds wheel's ring. The rim of the dash's own case lies over
    /// the dial's edge as long as the housing shows.
    fn draw_plate(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let (to, key) = (p.current_transform(), self.still_key());
        match &self.art.of(self.view).plate {
            Some(set) => {
                let tiles = Tiles::new(&to, g.plate_frame, g.plate, 30);
                art::fixed_tiled(p, set, g.plate_frame, &tiles, key);
            }
            None => self.draw_plate_vectors(p, g, pal),
        }
        if !self.housed {
            return;
        }
        match &self.art.movement.case {
            Some(set) => {
                let tiles = Tiles::new(&to, case::FRAME, &case::RIM, 30);
                art::fixed_tiled(p, set, case::FRAME, &tiles, key);
            }
            None => p.stroke(
                &Shape::Polygon { points: &case::BLACK },
                pal.roles.ink.intensity(0.10),
                Stroke::new(3.0),
            ),
        }
    }

    /// The movement under the hands: the split-seconds wheel's teeth and pins, on the ring that lies
    /// in the plate, the clamp's arms and blade springs over them, and the column wheel.
    fn draw_movement(&self, p: &mut Painter<'_>, g: &Geom) {
        let key = self.still_key();
        let piv = g.pivot();
        let m = &self.art.movement;
        // Teeth that pass faster than the eye follows show as one even band.
        let rect = g.placed(mech::TEETH);
        let at = Turned {
            pivot: piv,
            turn: self.split.turn(),
        };
        let tiles = Tiles::new(&p.current_transform(), rect, &mech::TEETH_AREA, 16);
        let blur = self.split.blur();
        for (set, share) in [(&m.teeth, 1.0 - blur), (&m.teeth_blur, blur)] {
            if let Some(set) = set {
                art::fixed_turned_tiled(p, set, rect, &tiles, key, at, share);
            }
        }
        if let Some(set) = &m.pins {
            let a = self.split_deg + mech::PINS_AT_DEG;
            if a.abs() < mech::PINS_SHOWN_DEG {
                art::turning_run(p, set, g.placed(mech::PINS), key, piv, &mut |put| put(a));
            }
        }
        let open = self.jaws.open();
        for (parts, sets, shadows, throw) in [
            (&mech::ARMS, &m.arms, &m.arm_shadows, mech::ARM_THROW),
            (&mech::BLADES, &m.blades, &m.blade_shadows, mech::BLADE_THROW),
        ] {
            for ((part, set), dark) in parts.iter().zip(sets).zip(shadows) {
                let at = Turned {
                    pivot: part.pivot,
                    turn: part.open * open,
                };
                if let Some(dark) = dark {
                    art::shadow(p, *dark, part.rect, key, at, throw);
                }
                if let Some(set) = set {
                    art::fixed_turned(p, set, part.rect, key, at);
                }
            }
        }
        let square = |half: f32| Rect::from_center_size(mech::COLUMN, vec2(2.0 * half, 2.0 * half));
        if let Some(set) = &m.column {
            let at = Turned {
                pivot: mech::COLUMN,
                turn: self.column_wheel.turn(),
            };
            art::turning(p, set, square(mech::COLUMN_HALF), key, at);
        }
        if let Some(set) = &m.column_screw {
            art::fixed(p, set, square(mech::COLUMN_SCREW_HALF), key);
        }
    }

    /// The movement's bridge, over the hands' roots.
    fn draw_bridge(&self, p: &mut Painter<'_>, pal: &Palette) {
        match &self.art.movement.bridge {
            Some(set) => art::fixed(p, set, mech::BRIDGE, self.still_key()),
            None => p.fill(
                &Shape::round_rect(Rect::from_points(vec2(-390.0, 224.0), vec2(390.0, 239.6)), 6.0),
                pal.roles.ink.intensity(0.10),
            ),
        }
    }

    /// The hood's dial where its picture is missing: black from the rail down, so that the print, the
    /// hands and the readouts read over a white bonnet too.
    fn draw_ground(p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let Some([solid, gone]) = g.ground else { return };
        let (r0, r1) = (g.piv - gone, g.rail[0] - 2.0);
        let fan = Shape::arc(
            g.pivot(),
            0.5 * (r0 + r1),
            r1 - r0,
            kit_angle(-RAIL_DEG),
            fh6_kit::deg(2.0 * RAIL_DEG),
            Cap::Butt,
        );
        let black = pal.roles.oled_black;
        let down = Gradient::linear(vec2(0.0, solid), vec2(0.0, gone))
            .stop(0.0, black)
            .stop(0.5, black.with_alpha(0.55))
            .stop(1.0, black.with_alpha(0.0));
        p.scoped(|p| {
            p.clip(g.plate_frame, 0.0);
            p.fill(&fan, down);
        });
    }

    /// The plate as vectors when its render is missing: the black dial, rail, flange, double baton.
    fn draw_plate_vectors(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        if self.housed {
            p.fill(&Shape::Polygon { points: &case::BLACK }, pal.roles.oled_black);
        }
        Self::draw_ground(p, g, pal);
        let piv = g.pivot();
        let metal = pal.roles.ink.intensity(0.22);
        let rail_mid = g.rail[0] - 0.5 * g.rail[1];
        p.fill(
            &Shape::arc(
                piv,
                rail_mid,
                g.rail[1],
                kit_angle(-RAIL_DEG),
                fh6_kit::deg(2.0 * RAIL_DEG),
                Cap::Butt,
            ),
            metal,
        );
        let tm = 0.5 * (g.track[0] + g.track[1]);
        let tw = g.track[1] - g.track[0];
        p.fill(
            &Shape::arc(piv, tm, tw, kit_angle(-FAN_DEG), fh6_kit::deg(FAN_DEG), Cap::Butt),
            pal.roles.ink.intensity(0.012),
        );
        p.fill(
            &Shape::arc(piv, tm, tw, kit_angle(0.0), fh6_kit::deg(LIMIT_DEG), Cap::Butt),
            pal.roles.warning.intensity(0.08),
        );
        let off = 0.5 * (g.double[0] + g.double[1]);
        for sg in [-1.0, 1.0] {
            let r = Rect::from_points(
                vec2(sg * off - 0.5 * g.double[0], g.piv - g.baton[1] - 2.0),
                vec2(sg * off + 0.5 * g.double[0], g.piv - g.baton[0] + 4.0),
            );
            p.fill(&Shape::round_rect(r, 1.5), pal.roles.caution.intensity(0.25));
        }
    }

    /// What of the track is lit: the build-up or the coach's band, and the shift's and the limiter's
    /// lamps.
    fn lit(&self, pal: &Palette) -> [Option<Lit>; 3] {
        let from = self.scale.angle(BUILD_FROM * self.scale.shift);
        let shift = shift_color(pal);
        let even = |from: f32, to: f32, color: Color| Lit {
            from,
            to,
            ends: [color; 2],
            cover: 1.0,
            halo: false,
        };
        let first = match self.catchup.coach() {
            // From the held hand to the shift point of the gear that was left.
            Some(held) => {
                let (a, b) = (held.deg(), held.mark(0.0));
                let color = band_color(band(held.miss()), pal).intensity(0.95);
                Some(even(a.min(b), a.max(b), color))
            }
            // Under the shift lamp's luminance all the way (RL11): the shift is the brightest.
            None if self.lights.stage() == Stage::Build => {
                let cream = pal.roles.ink.lerp(pal.roles.caution, 0.15);
                let tip = cream.lerp(shift, 0.55);
                Some(Lit {
                    from,
                    to: self.main_deg,
                    ends: [cream, tip].map(|c| c.intensity(BUILD_LEVEL)),
                    cover: 1.0,
                    halo: false,
                })
            }
            None => None,
        };
        let on = |level: f32| level > 0.0;
        let (amber, red) = (self.lights.shift(), self.lights.red());
        [
            first,
            on(amber).then(|| Lit {
                cover: cover(amber),
                ..even(from, 0.0, lamp(shift, amber))
            }),
            on(red).then(|| Lit {
                cover: red.min(1.0),
                halo: true,
                ..even(0.0, LIMIT_DEG, pal.roles.warning.fade(red))
            }),
        ]
        .map(|lit| lit.filter(|l| l.to - l.from > 0.05))
    }

    /// The live light on the chapter track, what it throws on the metal round it, and the double
    /// baton's inlay.
    fn draw_track_light(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, lit: &[Option<Lit>; 3]) {
        let art = self.art.of(self.view);
        let piv = g.pivot();
        let r = 0.5 * (g.track[0] + g.track[1]);
        let w = g.track[1] - g.track[0] - 1.2;
        let shade = art.track_shade.map(|id| ImagePaint::new(id, g.placed(g.shade_frame)));
        for l in lit.iter().flatten() {
            let shape = Shape::arc(piv, r, w, kit_angle(l.from), fh6_kit::deg(l.to - l.from), Cap::Butt);
            if l.halo {
                p.glow(&shape, l.ends[0].fade(HALO[0]), Glow::new(HALO[1], 1.0));
            } else {
                let reach = (END_GLOW[0] / r).to_degrees();
                for (end, far, color) in [(l.from, l.from - reach, l.ends[0]), (l.to, l.to + reach, l.ends[1])] {
                    let beside = Shape::arc(piv, r, w, kit_angle(end.min(far)), fh6_kit::deg(reach), Cap::Butt);
                    let fade = Gradient::linear(g.at(r, end), g.at(r, far))
                        .stop(0.0, color.fade(END_GLOW[1]))
                        .stop(0.43, color.fade(0.32 * END_GLOW[1]))
                        .stop(1.0, color.fade(0.0));
                    p.fill(&beside, fade);
                }
            }
            if l.ends[0] == l.ends[1] {
                p.fill(&shape, l.ends[0]);
            } else {
                let along = Gradient::linear(g.at(g.track[1], l.from), g.at(g.track[1], l.to));
                p.fill(&shape, along.stop(0.0, l.ends[0]).stop(1.0, l.ends[1]));
            }
            if let Some(shade) = shade {
                p.fill(&shape, shade);
            }
        }
        // What the lamps throw on the rail, the fillet and the batons.
        let shift = shift_color(pal);
        let lamp = match lit {
            [_, Some(l), _] => Some((l, shift.intensity(self.lights.shift()))),
            [Some(l), None, _] if self.catchup.coach().is_none() => {
                let cream = pal.roles.ink.lerp(pal.roles.caution, 0.15);
                Some((l, cream.lerp(shift, 0.4).intensity(BUILD_LEVEL)))
            }
            _ => None,
        };
        if let (Some((l, color)), Some(image)) = (lamp, art.glow.shift) {
            art::mirrored(p, image, g, [l.from, l.to], color);
        }
        let mut thrown = |image, frame: Rect, color: Color| {
            if let Some(image) = image {
                art::light(p, image, g.placed(frame), &[], color);
            }
        };
        let red = self.lights.red();
        if red > 0.0 {
            thrown(art.glow.red, g.red_light, pal.roles.warning.intensity(red));
        }
        // The double baton's blocks of lume: dark until the limiter, and the only strobe.
        let strobe = self.lights.inlay();
        if strobe > 0.0 && art.glow.inlay.is_some() {
            thrown(art.glow.inlay, g.inlay_light, self.inlay(pal));
        } else if art.glow.inlay.is_none() {
            let off = 0.5 * (g.double[0] + g.double[1]);
            for x in [-off, off] {
                p.fill(&Shape::round_rect(g.placed(g.lume_block(x)), 1.0), self.inlay(pal));
            }
        }
    }

    /// The printed railway: its two circles and its ticks, light on the dark track, dark over a lit
    /// stretch of it.
    fn draw_railway(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, lit: &[Option<Lit>; 3]) {
        const THIN: f32 = 0.9;
        let s = self.scale;
        let (print, dark) = (self.print(pal), warm_ink(pal).intensity(PRINT_OVER_LIGHT));
        let at = |a: f32| print.lerp(dark, covered(lit, a));
        let rails = [g.track[0] + 3.0, g.track[1] - 3.0];
        let marked = |rpm: f32| rpm.clamp(0.0, MARKED_RPM);
        let steps = |from: f32, to: f32, step: u32| {
            let n = |rpm: f32| marked(rpm) / step as f32;
            (n(from).ceil() as u32..=n(to).floor() as u32).map(move |k| k * step)
        };
        let angle = |rpm: u32| s.angle(rpm as f32);
        // The kit paints the whole box round a shape, and the box round a fan is mostly empty. So the
        // circles are cut at every 500 rpm, and each tick is drawn by itself: a `TickRing` would
        // paint the square round its full circle.
        let mut from = s.angle(s.lowest());
        for end in steps(s.lowest(), s.limit, 500).map(angle).chain([LIMIT_DEG]) {
            while end - from > 0.01 {
                let edges = lit.iter().flatten().flat_map(|l| [l.from, l.to]);
                let to = edges.filter(|e| e - from > 0.01).fold(end, f32::min);
                let sweep = fh6_kit::deg(to - from);
                for r in rails {
                    let circle = Shape::arc(g.pivot(), r, THIN, kit_angle(from), sweep, Cap::Butt);
                    p.fill(&circle, at(0.5 * (from + to)));
                }
                from = to;
            }
        }
        let below = steps(s.lowest(), s.shift, s.fine_step(rails[0]));
        let above = steps(s.shift + 1.0, s.limit, s.red_step(rails[0]));
        for rpm in below.chain(above) {
            let (width, outer) = match rpm {
                n if n % 1000 == 0 => (3.2, rails[1]),
                n if n % 500 == 0 => (2.2, rails[1]),
                n if n % 50 == 0 && (n % 100 == 0 || rpm as f32 <= s.shift) => (1.1, rails[1] - 7.0),
                _ => (1.1, rails[0] + 8.0),
            };
            let a = angle(rpm);
            let mark = Shape::Line {
                a: g.at(rails[0], a),
                b: g.at(outer, a),
                width_a: width,
                width_b: width,
                cap: Cap::Butt,
            };
            p.fill(&mark, at(a));
        }
    }

    /// The scale's unit in the track's free end, set round it as a watch's flange carries its maker's
    /// name (reference 06).
    fn draw_unit_of_scale(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let style = TextStyle::new(self.faces.own.dial.font, g.legend)
            .paint(self.print(pal))
            .align(Align::Center, VAlign::CapMiddle);
        let r = 0.5 * (g.track[0] + g.track[1]);
        let cells = UNIT_OF_SCALE.map(|letter| {
            let is = p.measure(letter, &style);
            is.width + 0.16 * is.em
        });
        let mut along = -0.5 * cells.iter().sum::<f32>();
        for (letter, cell) in UNIT_OF_SCALE.into_iter().zip(cells) {
            let a = 0.5 * (LIMIT_DEG + FAN_DEG) + ((along + 0.5 * cell) / r).to_degrees();
            along += cell;
            if letter != " " {
                p.scoped(|p| {
                    p.rotate_about(fh6_kit::deg(a), g.pivot());
                    p.text(g.at(r, 0.0), letter, &style);
                });
            }
        }
    }

    /// The printed dial over the lit track: the railway, the coach's marks, the batons and numerals.
    fn draw_dial(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, lit: &[Option<Lit>; 3], face: Face) {
        self.draw_railway(p, g, pal, lit);
        self.draw_unit_of_scale(p, g, pal);
        // The coach's marks are lamps, dark while there is nothing to coach: at −300, −100 and +100
        // rpm of the shift point of the gear that was left, because the dial may already have turned
        // to the next one's.
        if let Some(held) = self.catchup.coach() {
            for (d, b) in [(-CAUTION_RPM, Band::Caution), (-GO_RPM, Band::Go), (GO_RPM, Band::Go)] {
                let a = held.mark(d);
                let mark = Shape::Line {
                    a: g.at(g.track[0], a),
                    b: g.at(g.track[1] + 4.0, a),
                    width_a: 2.2,
                    width_b: 2.2,
                    cap: Cap::Butt,
                };
                p.fill(&mark, band_color(b, pal).intensity(0.7));
            }
        }
        // Applied batons at the numbered marks, then the numerals inside them (each a run of its own,
        // so the kit merges them).
        let marks = |f: &mut dyn FnMut(u32, f32)| self.marks(g, &face.metrics, f);
        match &self.art.of(self.view).baton {
            Some(set) => {
                let rect = g.placed(g.baton_frame);
                art::turning_run(p, set, rect, self.still_key(), g.pivot(), &mut |put| {
                    marks(&mut |_, a| put(a));
                });
            }
            None => marks(&mut |_, a| {
                let shape = Shape::line(g.at(g.baton[0], a), g.at(g.baton[1], a), g.baton[2]);
                p.fill(&shape, pal.roles.caution.intensity(0.22));
            }),
        }
        let num_style = TextStyle::new(face.font, g.num[1])
            .paint(self.print(pal))
            .align(Align::Center, VAlign::CapMiddle);
        marks(&mut |k, a| {
            let a = g.numeral_deg(&face.metrics, k, a);
            let [r, cap] = g.numeral(&face.metrics, k, a);
            p.text(g.at(r, a), NUMERALS[k as usize], &TextStyle { cap, ..num_style });
        });
    }

    /// Calls `f` with every numbered mark (thousands of rpm) and its angle. One that would stand in
    /// the double baton, or with its numeral over the envelope's edge, is left out, baton and all.
    fn marks(&self, g: &Geom, metrics: &Metrics, f: &mut dyn FnMut(u32, f32)) {
        let s = &self.scale;
        let every = s.mark_step(g.num[0]);
        let first = ((s.lowest() / 1000.0).ceil() as u32).max(1);
        let last = ((s.limit / 1000.0).floor() as u32).min(NUMERALS.len() as u32 - 1);
        for k in (first..=last).filter(|k| k % every == 0) {
            let a = s.angle(k as f32 * 1000.0);
            let [r, cap] = g.numeral(metrics, k, a);
            let foot = g.at(r, a).y + 0.5 * cap;
            if a.abs() >= TWELVE_KEEP_OUT_DEG && foot <= g.env.max.y - 4.0 {
                f(k, a);
            }
        }
    }

    /// The two hands. The split hand rides over the main one: it throws a long soft shadow on the dial
    /// and a short one on the gold. The main hand's lume takes the shift colour at the shift point.
    fn draw_hands(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let art = self.art.of(self.view);
        let (Some(main), Some(split)) = (&art.hand, &art.split) else {
            return self.draw_hands_vectors(p, g, pal);
        };
        let key = self.hand_key();
        let pose = |frame: Rect, turn: f32| Pose {
            rect: g.placed(frame),
            pivot: g.pivot(),
            turn,
            fade: g.hand_fade,
            leaves: g.hand_leaves(turn),
        };
        let gold = pose(g.hand_frame, self.main_deg);
        let blue = pose(g.split_frame, self.split_deg);
        for (dark, at, throw, wider) in [
            (art.hand_shadow, gold, HAND_THROW[0], 0.0),
            (art.split_shadow, blue, HAND_THROW[1], SPLIT_SHADOW_PAD),
        ] {
            if let Some(dark) = dark {
                let rect = Rect {
                    min: at.rect.min - vec2(wider, 0.0),
                    max: at.rect.max + vec2(wider, 0.0),
                };
                let well = g.mech.then_some([OPENING, throw + DEEPER]);
                art::hand_shadow(p, dark, Pose { rect, ..at }, key, throw, well);
            }
        }
        art::hand(p, main, gold, key);
        art::light_along(p, &gold_outline(g, g.root), [g.root, g.tip], gold, key);
        let amber = self.lights.shift();
        match art.glow.lume {
            Some(lume) if amber > 0.0 => art::hand_light(p, lume, gold, lamp(shift_color(pal), amber)),
            Some(_) => {}
            None => self.draw_lume(p, g, pal, None),
        }
        // Further apart than the main hand is wide, the split hand has only the dial under it.
        let apart = (self.main_deg - self.split_deg).to_radians().abs() * (LANCE[0] * g.tip);
        if let Some(near) = art.split_near.filter(|_| apart < 2.0 * HAND_HALF[1]) {
            // From where the root of the hand is whole.
            let foot = if gold.leaves > 0.0 {
                (g.piv - g.hand_fade[0]) / self.main_deg.to_radians().cos().max(0.1)
            } else {
                g.root
            };
            art::shadow_on(p, near, blue, key, NEAR_THROW, (gold_outline(g, foot), self.main_deg));
        }
        art::hand(p, split, blue, key);
        let reach = [g.root, g.tip - SPLIT_SHORTER];
        art::light_along(p, &blue_outline(g), reach, blue, key);
        art::gleam(p, SPLIT_FLANK, reach, blue, key);
    }

    /// The light in the main hand's lume, cut as the recipe cuts its slot (`main_hand`); `idle` is
    /// its colour with no light in it, for a hand that has no render.
    fn draw_lume(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, idle: Option<Color>) {
        let amber = self.lights.shift();
        if amber <= 0.0 && idle.is_none() {
            return;
        }
        let (b0, b1) = (LANCE[0] * g.tip, LANCE[1] * g.tip);
        let at = |w: f32, r: f32| vec2(w, g.piv - r);
        let slot = Shape::Polygon {
            points: &[
                at(-1.5, b0 + 14.0),
                at(-6.4, b1 - 1.0),
                at(0.0, g.tip - 21.0),
                at(6.4, b1 - 1.0),
                at(1.5, b0 + 14.0),
            ],
        };
        p.scoped(|p| {
            p.rotate_about(fh6_kit::deg(self.main_deg), g.pivot());
            if let Some(color) = idle {
                p.fill(&slot, color);
            }
            if amber > 0.0 {
                let shift = shift_color(pal);
                p.glow(&slot, shift.fade(0.55 * amber), Glow::new(2.2, 0.8));
                p.fill(&slot, shift.fade(amber));
            }
        });
    }

    /// The hands as vectors when their renders are missing.
    fn draw_hands_vectors(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let piv = g.pivot();
        let (b0, b1) = (LANCE[0] * g.tip, LANCE[1] * g.tip);
        let at = |w: f32, r: f32| vec2(w, g.piv - r);
        // Both start where the fade would.
        let root = |a: f32| {
            let start = (g.piv - g.hand_fade[0]) / a.to_radians().cos().max(0.1);
            if g.hand_leaves(a) > 0.0 { start } else { g.root }.clamp(g.root, g.tip - 1.0)
        };
        let r = root(self.main_deg);
        p.scoped(|p| {
            p.rotate_about(fh6_kit::deg(self.main_deg), piv);
            let gold = pal.roles.caution.intensity(0.35);
            if r < b0 {
                p.fill(&Shape::line(at(0.0, r), at(0.0, b0), 10.0), gold);
            }
            let head = [at(-5.0, b0), at(-11.0, b1), at(0.0, g.tip), at(11.0, b1), at(5.0, b0)];
            p.fill(&Shape::Polygon { points: &head }, gold);
        });
        self.draw_lume(p, g, pal, Some(pal.roles.ink.intensity(0.7)));
        p.scoped(|p| {
            p.rotate_about(fh6_kit::deg(self.split_deg), piv);
            let from = at(0.0, root(self.split_deg));
            p.fill(
                &Shape::line(from, at(0.0, g.tip - SPLIT_SHORTER), 2.2),
                pal.primary_text,
            );
        });
    }

    /// The gear lens: the gear with its black keyline over the hands that pass under it, what the
    /// sapphire reflects, the rendered setting, and at the shift point the sapphire's bevel alight.
    fn draw_lens(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, font: FontId) {
        let art = self.art.of(self.view);
        let [r0, r1, half, cap] = g.lens;
        let key = self.still_key();
        let frame = g.placed(g.lens_frame);
        let gear = match self.gear {
            Gear::Reverse => "R",
            Gear::Neutral => "N",
            Gear::Forward(n) => NUMERALS[usize::from(n.min(25))],
        };
        let c = g.at(0.5 * (r0 + r1), 0.0);
        let cap = if matches!(self.gear, Gear::Forward(10..)) {
            cap * 0.78
        } else {
            cap
        };
        let whole = TextStyle::new(font, cap)
            .paint(warm_ink(pal))
            .align(Align::Center, VAlign::CapMiddle);
        // A wide font of the driver's is set smaller, so that it keeps off the setting.
        let fit = (g.gear_room(cap) / p.measure(gear, &whole).width.max(1.0)).min(1.0);
        let face = TextStyle {
            cap: cap * fit,
            ..whole
        };
        let well = Shape::arc(
            g.pivot(),
            0.5 * (r0 + r1),
            r1 - r0,
            kit_angle(-half),
            fh6_kit::deg(2.0 * half),
            Cap::Butt,
        );
        p.fill(&well, pal.roles.oled_black.fade(SETTING_SHADE));
        let keyline = outlined(p, face, GEAR_KEYLINE).paint(pal.roles.oled_black);
        p.text(c, gear, &keyline);
        p.text(c, gear, &face);
        let to = p.current_transform();
        match &art.crystal {
            Some(set) => {
                let tiles = Tiles::new(&to, frame, &g.sapphire(), 15);
                art::reflection(p, set, frame, &tiles, key);
            }
            None => {
                // The sapphire's inner bevel as a faint keyline.
                let hi = half - (6.2 / r0).to_degrees();
                sector_outline(p, g, r0 + 6.0, r1 - 6.0, hi, 1.0, pal.roles.ink.intensity(0.035));
            }
        }
        match &art.setting {
            Some(set) => {
                let tiles = Tiles::new(&to, frame, &g.setting(), 15);
                art::fixed_tiled(p, set, frame, &tiles, key);
            }
            None => sector_outline(p, g, r0, r1, half, 6.0, pal.roles.ink.intensity(0.25)),
        }
        let amber = self.lights.shift();
        if amber > 0.0 {
            let shift = shift_color(pal);
            if let Some(bevel) = art.glow.lens {
                art::light(p, bevel, frame, &g.lens_light(), shift.intensity(amber));
            } else {
                let c = shift.fade(amber);
                sector_glow(p, g, r0, r1, half, c);
                sector_outline(p, g, r0, r1, half, 3.0, c);
            }
        }
    }

    /// Speed, unit, the shot group and the logo zone.
    fn draw_readouts(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, face: Face) {
        let warm = warm_ink(pal);
        let print = self.print(pal);
        // No wider in the driver's font than in the dash's own, which fills the room up to the track.
        let fit = face.metrics.fit(&self.faces.own.speed.metrics);
        let speed_style = TextStyle::new(face.font, g.speed[2] * fit)
            .paint(warm)
            .tabular()
            .tracking(face.digit_tracking())
            .align(Align::Center, VAlign::CapMiddle);
        // As many cells as it has digits, about the axis the unit and the logo stand on: a digit only
        // moves when the count of them changes.
        let speed = self.speed.value();
        let cells = match speed {
            ..=9 => 1,
            10..=99 => 2,
            _ => 3,
        };
        let x = g.speed[0] + face.onto_axis(speed_style.cap);
        p.number(vec2(x, g.speed[1]), speed, cells, &speed_style, None);
        let unit = match self.unit {
            SpeedUnit::Mph => "mph",
            SpeedUnit::Kmh => "km/h",
        };
        let unit_style = TextStyle::new(self.faces.own.dial.font, 25.0)
            .paint(print)
            .tracking(0.022)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(g.unit, unit, &unit_style);
        // The shot group: inner ring ±100 rpm, outer ±300; a trail bends at each shift's distance. A minus and
        // a plus stand on the outer ring, as on a regulator's scale: early to the left, late to the right.
        let c = vec2(g.shot[0], g.shot[1]);
        let k = g.shot[2];
        let ring = warm.intensity(0.128);
        p.stroke(&Shape::circle(c, 100.0 * k), warm.intensity(0.176), Stroke::new(1.4));
        for (from, sweep) in [(-12.0, 24.0), (41.0, 278.0)] {
            let part = Shape::arc(c, 300.0 * k, 1.4, kit_angle(from), fh6_kit::deg(sweep), Cap::Butt);
            p.fill(&part, ring);
        }
        for (at, along) in [(-20.0, vec2(7.0, 0.0)), (20.0, vec2(7.0, 0.0)), (20.0, vec2(0.0, 7.0))] {
            let sign = c + vec2(at, -40.0);
            p.fill(&Shape::line(sign - along, sign + along, 4.0), print);
        }
        p.fill(&Shape::line(c - vec2(50.0, 0.0), c + vec2(50.0, 0.0), 1.2), ring);
        p.fill(&Shape::line(c - vec2(0.0, 50.0), c + vec2(0.0, 50.0), 1.2), ring);
        draw_trail(p, c, k, self.catchup.shots(), pal);
        // The logo zone: the car's emblem or wordmark, or the driver's own name, in one wide zone
        // on the speed's own axis (a 966x70 wordmark reads at 1:1 from 188 px on), printed like the
        // numerals. The dial variant lays its ink on thinner, so it starts from a stronger one.
        let mut own = *pal;
        own.roles.ink = print.intensity(255.0 / 215.0);
        logo_zone(p, g.name_zone, &self.logo, self.faces.wide, LogoVariant::Dial, &own);
    }
}

/// The shift counter's trail: how far down the next shift lies (px), how wide the trail is, and how strong it is
/// at the oldest of five shifts and just before the newest.
const TRAIL_STEP: f32 = 9.0;
const TRAIL_WIDTH: f32 = 3.6;
const TRAIL: [f32; 2] = [0.10, 0.80];
/// Its head, the newest shift: the radius of the lamp and of its hot middle (px), and how far its glow reaches.
const TRAIL_HEAD: [f32; 2] = [4.6, 2.2];
const TRAIL_GLOW: f32 = 4.0;

/// Half the main hand's width: its stem, and its lance at its widest (the recipe's `main_hand`).
const HAND_HALF: [f32; 2] = [5.2, 11.0];

/// How much shorter the split hand is than the main one (px), half its width at its root, past its middle, near
/// its tip and at its tip (the recipe's `split_hand`), and its lit flank where the light stands on it.
const SPLIT_SHORTER: f32 = 11.0;
const SPLIT_HALF: [f32; 4] = [2.9, 2.3, 1.84, 0.6];
const SPLIT_FLANK: [f32; 2] = [-1.9, 0.1];

/// The split hand's outline at 12 o'clock (anchor-relative).
fn blue_outline(g: &Geom) -> [Vec2; 8] {
    let (r0, r1) = (g.root, g.tip - SPLIT_SHORTER);
    let r = [r0, r0 + 0.55 * (r1 - r0), r1 - 26.0, r1];
    std::array::from_fn(|i| {
        let (k, side) = if i < 4 { (i, -1.0) } else { (7 - i, 1.0) };
        vec2(side * SPLIT_HALF[k], g.piv - r[k])
    })
}

/// The main hand's outline at 12 o'clock from `foot` px off the pivot on (anchor-relative).
fn gold_outline(g: &Geom, foot: f32) -> [Vec2; 7] {
    let [stem, wide] = HAND_HALF;
    let (b0, b1) = (LANCE[0] * g.tip, LANCE[1] * g.tip);
    let at = |w: f32, r: f32| vec2(w, g.piv - r);
    let foot = foot.clamp(g.root, b0 - 1.0);
    [
        at(-stem, foot),
        at(-stem, b0),
        at(-wide, b1),
        at(0.0, g.tip),
        at(wide, b1),
        at(stem, b0),
        at(stem, foot),
    ]
}

/// The last shifts on the counter as one trail, `k` px for each rpm from the shift point: it starts at the oldest,
/// hardly to be seen, bends at each shift and ends in the newest, which glows. How long it is says how many there are.
fn draw_trail(p: &mut Painter<'_>, c: Vec2, k: f32, shots: &ShotRing, pal: &Palette) {
    let last = (catchup::SHOTS - 1) as f32;
    let reach = vec2(0.0, 0.5 * last * TRAIL_STEP);
    let mut at = [c; catchup::SHOTS];
    let mut tail = Gradient::linear(c - reach, c + reach);
    let mut newest = None;
    let first = catchup::SHOTS - shots.len();
    for (i, at) in at.iter_mut().enumerate().take(shots.len()) {
        let Some(d) = shots.get(i) else { continue };
        let along = (first + i) as f32 / last;
        *at = c - reach + vec2((d * k).clamp(-42.0, 42.0), along * 2.0 * reach.y);
        let color = band_color(band(d), pal);
        tail = tail.stop(along, color.fade(TRAIL[0] + (TRAIL[1] - TRAIL[0]) * along));
        newest = Some((*at, band(d)));
    }
    let Some((head, verdict)) = newest else { return };
    let [color, hot] = lamp_colors(verdict, pal);
    if shots.len() > 1 {
        let line = Shape::Polyline {
            points: &at[..shots.len()],
            width: TRAIL_WIDTH,
            closed: false,
        };
        p.glow(&line, tail, Glow::new(0.5 * TRAIL_GLOW, 0.5));
        p.fill(&line, tail);
    }
    p.glow(
        &Shape::circle(head, TRAIL_HEAD[0]),
        color.fade(0.7),
        Glow::new(TRAIL_GLOW, 1.0),
    );
    p.fill(&Shape::circle(head, TRAIL_HEAD[0]), color);
    p.fill(&Shape::circle(head, TRAIL_HEAD[1]), hot);
}

/// The lamp of the newest shift, and its hot middle.
fn lamp_colors(b: Band, pal: &Palette) -> [Color; 2] {
    let color = band_color(b, pal);
    [color, color.lerp(warm_ink(pal), 0.75)]
}

/// The colour of a band.
fn band_color(b: Band, pal: &Palette) -> Color {
    match b {
        Band::Go => pal.roles.go,
        Band::Caution => pal.roles.caution,
        Band::Warning => pal.roles.warning,
    }
}

/// The lens sector's outline (two arcs and two radial edges).
fn sector_outline(p: &mut Painter<'_>, g: &Geom, r0: f32, r1: f32, half: f32, w: f32, color: Color) {
    let piv = g.pivot();
    for r in [r0, r1] {
        p.fill(
            &Shape::arc(piv, r, w, kit_angle(-half), fh6_kit::deg(2.0 * half), Cap::Butt),
            color,
        );
    }
    for a in [-half, half] {
        p.fill(&Shape::line(g.at(r0 - 0.5 * w, a), g.at(r1 + 0.5 * w, a), w), color);
    }
}

/// The lens sector's glow (the setting lit at the shift point).
fn sector_glow(p: &mut Painter<'_>, g: &Geom, r0: f32, r1: f32, half: f32, color: Color) {
    let piv = g.pivot();
    let glow = Glow::new(6.0, 0.45);
    for r in [r0, r1] {
        p.glow(
            &Shape::arc(piv, r, 9.0, kit_angle(-half), fh6_kit::deg(2.0 * half), Cap::Butt),
            color,
            glow,
        );
    }
    for a in [-half, half] {
        p.glow(&Shape::line(g.at(r0, a), g.at(r1, a), 9.0), color, glow);
    }
}

impl Cluster for RattrapanteSector {
    fn update(&mut self, input: &FrameInput<'_>) {
        let s = input.signals;
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let other_view = input.view != self.view;
        self.view = input.view;
        let limit = if s.limiter_rpm >= MIN_LIMITER_RPM {
            s.limiter_rpm
        } else {
            s.max_rpm
        };
        let to = Scale::new(s.idle_rpm, s.shift_rpm, limit).on(Geom::of(input.view).fan);
        // The dash takes the car as it is on its first frame, for another car, on a change of the
        // race flag, in another view (its scale lies elsewhere) and after a gap in which it was hidden;
        // it never sweeps to catch up.
        let race_edge = s.race_on != self.race_on;
        let new_car = self.fresh || s.car_ordinal != self.car;
        let snap = new_car || race_edge || other_view || input.dt >= RESUME_DT;
        self.fresh = false;
        self.car = s.car_ordinal;
        self.race_on = s.race_on;
        if snap {
            self.turn.snap(to);
            self.hand.snap(s);
        } else {
            self.turn.update(to, dt);
            self.hand.update(s, dt);
        }
        self.scale = self.turn.scale();
        // One value a frame for each hand: its wheel, its shadow and its light all read it.
        self.main_deg = self.scale.angle(self.hand.value());
        let stood = self.hand.stands_at();
        if snap {
            self.catchup.snap(s, self.scale, stood, self.main_deg, new_car);
        } else {
            self.catchup.update(s, self.scale, stood, self.main_deg, dt);
        }
        self.split_deg = self.catchup.shown_deg();
        let shut = self.catchup.clamped();
        if snap {
            self.split.snap(self.split_deg);
            self.jaws.snap(shut);
            self.column.reset(self.column_target());
            self.light.snap(s.g_lat);
            self.lights.snap(s, input.limiter_style);
        } else {
            self.split.update(self.split_deg, shut, dt);
            self.jaws.update(shut, dt);
            self.column.update(self.column_target(), dt);
            self.light.update(s.g_lat, dt);
            self.lights.update(s, input.limiter_style, dt);
        }
        self.column_wheel.update(self.column.value(), false, dt);
        self.speed
            .update(if s.speed.is_finite() { s.speed.max(0.0) } else { 0.0 });
        self.unit = s.unit;
        self.gear = s.gear;
        self.face = face_light::chosen(input.config, ClusterTheme::RattrapanteSector);
        self.housed = self.geom().mech && housing::shown(input.config, ClusterTheme::RattrapanteSector);
        self.driver_font = Some(input.fonts.display).filter(|font| *font != self.faces.role_display);
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let pal = *p.palette();
        let g = self.geom();
        self.draw_plate(p, g, &pal);
        p.save();
        p.clip(g.env, 0.0);
        if g.mech {
            self.draw_movement(p, g);
        }
        let lit = self.lit(&pal);
        let numerals = self.numerals(p.fonts());
        self.draw_track_light(p, g, &pal, &lit);
        self.draw_dial(p, g, &pal, &lit, numerals.dial);
        self.draw_hands(p, g, &pal);
        if g.mech {
            self.draw_bridge(p, &pal);
        }
        self.draw_lens(p, g, &pal, numerals.gear.font);
        self.draw_readouts(p, g, &pal, numerals.speed);
        p.restore();
    }

    /// The counter keeps its last five shifts when the driver changes the camera.
    fn keeps_over_view_change(&self) -> bool {
        true
    }

    fn animating(&self) -> bool {
        self.hand.animating()
            || self.turn.animating()
            || self.catchup.animating()
            || self.jaws.animating()
            || !self.column.settled(self.column_target(), 1e-2)
            || self.split.animating()
            || self.light.animating()
            || self.lights.animating()
    }

    /// The shift counter shows the last [`catchup::SHOTS`] upshifts.
    fn history(&self) -> Option<History> {
        Some(History {
            seconds: SHOTS_S,
            road: None,
        })
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(RattrapanteSector::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::no_gpu::{assert_follows_the_limiter_style, assert_rev_light_stays_through_a_bounce, drive_bounce};
    use crate::review::REVS_CUT_RPM;
    use fh6_core::LimiterStyle;

    #[test]
    fn a_lone_figure_stands_on_the_speeds_own_axis() {
        let mut fonts = Fonts::new().expect("the embedded face");
        let font = fonts.role(FontRole::Display);
        fonts.ensure_preloaded(font);
        let face = Face::new(&fonts, font);
        for cap in [80.0, 100.0] {
            let style = TextStyle::new(font, cap).tabular().tracking(face.digit_tracking());
            let em = cap / fonts.cap_ratio(font);
            // The kit: a row centred by its cells, a figure in the middle of a cell without its tracking.
            let left = face.onto_axis(cap) - 0.5 * fonts.tabular_cell(&style);
            let middle = left + 0.5 * TABULAR_CELL_EM * em;
            assert!(middle.abs() < 0.01, "cap {cap}: {middle} px off");
        }
    }

    #[test]
    fn the_shift_is_amber_on_every_brand_and_outshines_the_build_up() {
        let base = Palette::family(&fh6_kit::Tokens::default(), "classicAnalog");
        for brand in [Color::WHITE, base.roles.go, base.roles.warning, base.primary] {
            let mut pal = base;
            pal.shift = brand;
            assert_eq!(shift_color(&pal), base.roles.caution);
        }
        // RL11: brighter than the brightest the build-up gets.
        let cream = base.roles.ink.lerp(base.roles.caution, 0.15);
        assert!(shift_color(&base).luminance() > cream.intensity(BUILD_LEVEL).luminance());
    }

    #[test]
    fn the_newest_shift_stands_out_on_the_counters_steel_by_brightness_alone() {
        // Half of the disc is darker than the first, hardly any of it lighter than the second.
        const STEEL: [f32; 2] = [0.005, 0.05];
        let pal = Palette::family(&fh6_kit::Tokens::default(), "classicAnalog");
        for b in [Band::Go, Band::Caution, Band::Warning] {
            for (c, steel) in lamp_colors(b, &pal).into_iter().zip(STEEL) {
                let over = (c.luminance() + 0.05) / (steel + 0.05);
                assert!(over >= 3.0, "{b:?}: {over:.2}:1");
            }
        }
    }

    #[test]
    fn the_inlay_follows_the_drivers_limiter_style() {
        assert_follows_the_limiter_style(ClusterTheme::RattrapanteSector, RattrapanteSector::new, |dash, pal| {
            vec![Some(dash.inlay(pal))]
        });
    }

    #[test]
    fn a_bounce_off_the_limiter_moves_no_hand_and_flashes_no_lamp() {
        let theme = ClusterTheme::RattrapanteSector;
        assert_rev_light_stays_through_a_bounce(theme, RattrapanteSector::new, |d| d.hand.value() / REVS_CUT_RPM);
        for style in LimiterStyle::ALL {
            // The engine drops by 3, 5 and 8% up to the lift on frame 102. The inlay alone may move.
            let mut held = Vec::new();
            drive_bounce(theme, RattrapanteSector::new, style, |i, d, _| {
                if (27..102).contains(&i) {
                    assert_eq!(d.main_deg, d.split_deg, "{style}, frame {i}: the split hand rides");
                    held.push([d.main_deg, d.lights.shift(), d.lights.red()]);
                }
            });
            assert_eq!(held.len(), 75);
            for (now, first) in held.iter().flat_map(|h| h.iter().zip(&held[0])) {
                assert!((now - first).abs() < 0.01, "{style}: {now} after {first}");
            }
        }
    }

    #[test]
    fn the_print_comes_back_as_a_lamp_goes_out() {
        let at = |level: f32| Lit {
            from: -6.0,
            to: 0.0,
            ends: [lamp(Color::WHITE, level); 2],
            cover: cover(level),
            halo: false,
        };
        // Dark against a lamp from the level it keeps on the limiter, and never darker than the lamp
        // is bright: 25 ms after a shift most of the print is there again.
        assert_eq!(covered(&[None, Some(at(1.0)), None], -3.0), 1.0);
        assert_eq!(covered(&[None, Some(at(SHIFT_ON_LIMITER)), None], -3.0), 1.0);
        let mut was = 1.0;
        for frame in 1..12 {
            let level = (-(frame as f32) / 60.0 / 0.025).exp();
            let now = covered(&[None, Some(at(level)), None], -3.0);
            assert!(now <= was, "frame {frame}: {now} after {was}");
            was = now;
        }
        assert!(was < 0.01, "{was}");
        assert_eq!(covered(&[None, Some(at(1.0)), None], -7.0), 0.0);
    }

    #[test]
    fn the_strobe_with_its_glow_stays_under_42_px() {
        for g in [geom::COCKPIT, geom::HOOD] {
            let off = 0.5 * (g.double[0] + g.double[1]);
            for x in [-off, off] {
                let block = g.lume_block(x);
                assert!(g.inlay_light.contains(block.min) && g.inlay_light.contains(block.max));
            }
            assert!(g.inlay_light.width() <= 42.0 && g.inlay_light.height() <= 42.0);
        }
    }

    #[test]
    fn the_shift_shows_more_light_than_the_limiter() {
        // RL11: the light that the lamps put on the panel, area times luminance.
        let pal = Palette::family(&fh6_kit::Tokens::default(), "classicAnalog");
        let [amber, red, white] = [shift_color(&pal), pal.roles.warning, pal.roles.ink].map(|c| c.luminance());
        for g in [geom::COCKPIT, geom::HOOD] {
            let track = |deg: f32| 0.5 * (g.track[0] + g.track[1]) * deg.to_radians() * (g.track[1] - g.track[0] - 2.0);
            // The build-up is shortest on a car that idles far below its shift point.
            let build = track((1.0 - BUILD_FROM) * g.fan);
            let [r0, r1, half, _] = g.lens;
            let setting = 3.0 * ((r0 + r1) * (2.0 * half).to_radians() + 2.0 * (r1 - r0));
            let (b0, b1) = (LANCE[0] * g.tip + 14.0, LANCE[1] * g.tip - 1.0);
            let lume = 0.5 * (3.0 + 12.8) * (b1 - b0) + 0.5 * 12.8 * (g.tip - 21.0 - b1);
            let inlay = 2.0 * g.double[0] * g.double[0];
            let shift = amber * (build + setting + lume);
            let limiter = SHIFT_ON_LIMITER * shift + red * track(LIMIT_DEG) + white * inlay;
            assert!(limiter < 0.95 * shift, "limiter {limiter}, shift {shift}");
        }
    }

    #[test]
    fn the_lens_holds_the_gear_where_the_hands_pass() {
        for g in [geom::COCKPIT, geom::HOOD] {
            let [r0, r1, _, cap] = g.lens;
            assert!(cap < r1 - r0, "the gear fits the lens radially");
            assert!(g.root < r0 && g.tip > r1, "the hands pass under the lens");
            let c = g.at(0.5 * (r0 + r1), 0.0);
            assert!(c.y - 0.5 * cap >= g.env.min.y && c.y + 0.5 * cap <= g.hand_fade[0]);
        }
    }
}
