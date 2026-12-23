//! Cymatic Resonance Field (`ClusterTheme::CymaticResonanceField`), catalog row 28.
//! Psychedelic category, Fluid / Generative family, cockpit and hood.
//!
//! A black machined Chladni plate, seen tilted, with dry sand settled on the nodal lines of the
//! true free-plate modes (`plate.rs`, `sand.rs`). The rpm tunes the plate: one of nine modes
//! sounds, (6,0) at the shift point, and the limiter has a tenth of its own, (2,2). A band change
//! re-forms the sand onto the new figure; an upshift or downshift throws it (one forced hop of the
//! whole plate) and it lands on the new figure. At idle nothing moves.
//!
//! The rev indication is built into the plate (rev-limiter spec RL1): the plate's smoked-glass
//! sand lip carries 2 × 24 light cells that fill from the front up both sides and meet at the
//! back rim under the gear, and light the ends of the sand's bars (`tint.rs`); steady in the shift
//! colour from the shift point; on the limiter the ring drops to half its light, the sand turns
//! to its orange, and only the jewel at the seam strobes (`lip.rs`).
//!
//! Penpot: page `07 · CymaticResonanceField` (`42d77dd3-2dcc-80ca-8009-04e31f0e5578`), board
//! round r1.3 (rows y 19200 cockpit and 21600 hood).
//!
//! Zones (local 4K px round the view's anchor, y down):
//!
//! | Zone | Cockpit | Hood | Rank |
//! |---|---|---|---|
//! | Z1 gear (Inter Tight 700) | cap 150 at (0, −205) | cap 110 at (0, −140) | 1 |
//! | Z1 lip ring (2 × 24 cells, meeting under the gear) | R a + 8, face 16 | R a + 8, face 13 | 1 |
//! | Z2 speed (Inter Tight 600, tabular, right edge) | cap 112 at (460, −205) | cap 88 at (350, −138) | 2 |
//! | Z2 unit (Inter Tight 600, on the speed's line, 20 px beside it) | cap 28 | cap 28 | 3 |
//! | Z3 numerals (Inter Tight 600, left arm, outside the lip) | cap 32 | none | 3 |
//! | Z4 plate and sand | a 560 at (0, 45), tilt 76° | a 500 at (0, 55), tilt 80° | 4 |
//! | Logo / custom name | 300 × 110 at (−420, −205) | 260 × 80 at (−330, −138) | 5 |
//! | Pane of smoked glass (`pane.rs`) | the host's own | 1088 × 396 round (0, −21), corners 40 | none |
mod flight;
mod lip;
mod pane;
mod plate;
mod sand;
mod tint;

use crate::common::hero_gear::HeroGear;
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use fh6_kit::cluster::Setup;
use fh6_kit::color::Oklch;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::{
    vec2, Affine, Align, BlendMode, Cluster, Color, FontId, FontRole, FrameInput, Gear, ImageId, ImagePaint, Layout,
    Logo, Painter, Palette, PaletteSource, Rect, Shape, Signals, SpeedUnit, TextStyle, Tokens, VAlign, Vec2, View,
};
use flight::{Bed, Place};
use lip::{at_luminance, Lip, RingGeom};
use sand::Grains;
use std::path::PathBuf;
use tint::{Edge, Tints};

/// The layout of one view (local 4K px round the anchor, y down).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    /// Index of this view's plate render (0 cockpit, 1 hood).
    slot: usize,
    /// The plate render's frame (local px round the plate centre; recipe `PlateView::frame_size`).
    plate_frame: Vec2,
    /// Plate radius and the cosine of its tilt (the vertical squash).
    a: f32,
    tilt_cos: f32,
    /// Plate centre.
    plate_c: Vec2,
    /// The lip ring: its radius past the plate's and its face height.
    lip_dr: f32,
    lip_h: f32,
    /// Gear centre and cap height.
    gear: Vec2,
    gear_cap: f32,
    /// Speed: right edge and cap-middle y; cap height; unit cap height.
    speed: Vec2,
    speed_cap: f32,
    unit_cap: f32,
    /// Logo zone, and the cap height of a name in it.
    logo: Rect,
    logo_cap: f32,
    /// Numeral cap height on the lip's left arm (0: no numerals).
    num_cap: f32,
    /// The pane of smoked glass under it all, where the host draws none.
    pane: Option<Rect>,
}

impl Geom {
    /// The lip ring's placement.
    fn ring(&self) -> RingGeom {
        RingGeom {
            center: self.plate_c,
            r: self.a + self.lip_dr,
            tilt_cos: self.tilt_cos,
            h: self.lip_h,
        }
    }

    /// Where a spot of the plate (on the unit disc) lies on the screen.
    fn on_plate(&self, p: Vec2) -> Vec2 {
        self.plate_c + vec2(p.x, p.y * self.tilt_cos) * self.a
    }

    /// What the gear covers, with 10 px of air: "N", its widest letter, is 0.84 of the cap height
    /// wide and "10" is 1.37.
    fn gear_box(&self, gear: Gear) -> Rect {
        let wide = if matches!(gear, Gear::Forward(10..)) {
            1.37
        } else {
            0.84
        };
        Rect::from_center_size(self.gear, vec2(wide, 1.0) * self.gear_cap).expand(10.0)
    }

    /// Where the speed's unit starts, on the line the speed stands on.
    fn unit(&self) -> Vec2 {
        self.speed + vec2(UNIT_GAP, self.speed_cap * 0.5)
    }
}

/// The cockpit view.
const COCKPIT: Geom = Geom {
    slot: 0,
    plate_frame: vec2(1180.0, 364.0),
    a: 560.0,
    tilt_cos: 0.241_922, // cos 76°
    plate_c: vec2(0.0, 45.0),
    lip_dr: 8.0,
    lip_h: 16.0,
    gear: vec2(0.0, -205.0),
    gear_cap: 150.0,
    speed: vec2(460.0, -205.0),
    speed_cap: 112.0,
    unit_cap: 28.0,
    logo: Rect {
        min: vec2(-570.0, -260.0),
        max: vec2(-270.0, -150.0),
    },
    logo_cap: 30.0,
    num_cap: 32.0,
    pane: None,
};

/// The hood view.
const HOOD: Geom = Geom {
    slot: 1,
    plate_frame: vec2(1060.0, 259.0),
    a: 500.0,
    tilt_cos: 0.173_648, // cos 80°
    plate_c: vec2(0.0, 55.0),
    lip_dr: 8.0,
    lip_h: 13.0,
    gear: vec2(0.0, -140.0),
    gear_cap: 110.0,
    speed: vec2(350.0, -138.0),
    speed_cap: 88.0,
    unit_cap: 28.0,
    logo: Rect {
        min: vec2(-460.0, -178.0),
        max: vec2(-200.0, -98.0),
    },
    logo_cap: 26.0,
    num_cap: 0.0,
    pane: Some(Rect {
        min: vec2(-544.0, -219.0),
        max: vec2(544.0, 177.0),
    }),
};

fn geom(view: View) -> &'static Geom {
    match view {
        View::Hood => &HOOD,
        View::Cockpit | View::Chase => &COCKPIT,
    }
}

/// The dash's family in the tokens.
const FAMILY: &str = "fluidGenerative";

/// Key azimuths of each render: rest, then the swing to each side.
const AZIMUTHS: usize = 3;
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;

/// A frame at least this long (s) follows a gap: the host caps `dt` at 0.1 s and skips updates
/// while the dash is hidden for a menu or a pause. The sand then lies on its figure at once, as
/// on the first frame, and no throw is replayed.
const RESUME_DT: f32 = 0.09;
/// In the pictures the 95th percentile of the grains has this share of the brightest glint's light.
const SAND_P95: f32 = 0.76;
/// A grain in the air is the streak that a shutter open for this long (s) sees, this wide (px);
/// one that lies still has this share of the sand's light, give or take its own.
const SHUTTER_S: f32 = 1.0 / 120.0;
const STREAK_W: f32 = 2.1;
const GRAIN_LIGHT: f32 = 0.62;
/// How much of a streak's length (px) takes from its light. All of it would be true to a camera
/// and too faint to follow.
const SMEAR: f32 = 0.6;
/// The eye adds up the four frames of a hop, so a grain that slows down at the top or touches the
/// plate is as dim as a streak of this length (px). That keeps it under the step of 0.10 in
/// relative luminance that counts as a flash (WCAG 2.3.1).
const HAZE: f32 = 9.5;
/// How far each way a grain's own light lies from the mean, at rest and in the air.
const SPREAD: f32 = 0.4;
const AIR_SPREAD: f32 = 0.1;
/// On the limiter the sand turns to the ring's orange, steadily: it eases in and out over this
/// long (s), so it never flashes.
const WARM_S: f32 = 0.25;
/// Relative luminance of the printed parts: a numeral the revs have passed (a live reading), one
/// they have not, the speed's unit, and a car's logo or a name.
const NUMERAL_LIT: f32 = 0.34;
const NUMERAL_UNLIT: f32 = 0.19;
const UNIT: f32 = 0.195;
const LOGO: f32 = 0.15;
/// From the speed's last cell to its unit, on the same line (px): 20 to 30 from ink to ink.
const UNIT_GAP: f32 = 20.0;
/// A car brand's colour nearer to the ring's orange than this (OKLCH degrees) would make the
/// build-up look like the shift.
const APART: f32 = 60.0;

/// The faces: one family, Inter Tight. `text` prints the unit, the numerals and a typed name.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    text: FontId,
    role_display: FontId,
}

/// The rendered hardware (`None` where a file is missing; each has a fallback).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Sprites {
    /// Per view (cockpit, hood), the three key azimuths.
    plate: [[Option<ImageId>; AZIMUTHS]; 2],
    /// Per view, the sheet of the settled figures.
    sand: [Option<ImageId>; 2],
}

/// `assets/clusters/cymatic_resonance_field/<name>`, when it is there.
fn asset(setup: &Setup<'_>, name: &str) -> Option<PathBuf> {
    let path = setup
        .assets?
        .join("clusters")
        .join("cymatic_resonance_field")
        .join(name);
    path.is_file().then_some(path)
}

/// Loads a picture of the dash when it is there.
fn load(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = asset(setup, name)?;
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            tracing::warn!(asset = %path.display(), %error, "a CymaticResonanceField asset did not load");
            None
        }
    }
}

/// The flying grains of every figure; none when the file is missing or is not the recipe's.
fn load_grains(setup: &Setup<'_>) -> Grains {
    let grains = asset(setup, "grains.bin")
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| Grains::read(&bytes));
    if grains.is_none() && setup.assets.is_some() {
        tracing::warn!("CymaticResonanceField's grains.bin did not load: no sand flies at a gear change");
    }
    grains.unwrap_or_default()
}

/// The frame's palette for this dash. The shift colour is the family's own, never the car brand's
/// (limiter line 2), and a brand whose colour lies too near to it gives the build-up and the
/// sand the family's own blue. A colour the driver chose stays.
fn apart(palette: Palette, tokens: &Tokens) -> Palette {
    let mut palette = palette.with_family_shift(tokens, FAMILY);
    let (brand, shift) = (palette.primary.to_oklch(), palette.shift.to_oklch());
    if palette.source == PaletteSource::Factory
        && brand.c >= tint::NEUTRAL
        && Oklch::hue_distance(brand.h, shift.h) < APART
    {
        palette.primary = Palette::family(tokens, FAMILY).primary;
    }
    palette
}

/// Weights of the renders (rest, −25°, +25°) for the virtual light's `angle` (radians).
fn light_weights(angle: f32) -> [f32; AZIMUTHS] {
    let d = (angle.to_degrees() - REST_DEG) / SWING_DEG;
    if !d.is_finite() {
        return [1.0, 0.0, 0.0];
    }
    let d = d.clamp(-1.0, 1.0);
    [1.0, (-d).max(0.0), d.max(0.0)]
}

/// Draws a set of azimuth renders over `rect`: the rest render at 1 minus the swing weights,
/// each swing render added at its weight (nothing is under them, so adding light is exact).
fn blend(p: &mut Painter<'_>, set: &[Option<ImageId>; AZIMUTHS], rect: Rect, w: &[f32; AZIMUTHS]) -> bool {
    let Some(base) = set[0] else {
        return false;
    };
    let mut swing = 0.0;
    for (image, &weight) in set.iter().zip(w).skip(1) {
        if image.is_some() && weight > 0.003 {
            swing += weight.clamp(0.0, 1.0);
        }
    }
    let swing = swing.min(1.0);
    if swing < 1.0 {
        p.scoped(|p| {
            p.set_opacity(1.0 - swing);
            p.fill(&Shape::rect(rect), ImagePaint::new(base, rect));
        });
    }
    for (image, &weight) in set.iter().zip(w).skip(1) {
        if let Some(image) = image {
            if weight > 0.003 {
                p.scoped(|p| {
                    p.set_blend(BlendMode::Add);
                    p.set_opacity(weight.min(1.0));
                    p.fill(&Shape::rect(rect), ImagePaint::new(*image, rect));
                });
            }
        }
    }
    true
}

/// Cymatic Resonance Field.
#[derive(Debug, Clone)]
pub struct CymaticResonanceField {
    faces: Faces,
    sig: Signals,
    palette: Palette,
    view: View,
    fresh: bool,
    light: VirtualLight,
    gear: HeroGear,
    speed: TabularSpeed,
    lip: Lip,
    /// The tokens' shift release hysteresis (rpm).
    hysteresis_rpm: f32,
    /// The sand's warmth on the limiter, 0..=1, and its colour there with the shift colour that
    /// one belongs to.
    warm: f32,
    hot: [Color; 2],
    logo: Logo,
    sprites: Sprites,
    /// The grains of every figure that fly at a gear change.
    grains: Grains,
    /// The figure on the plate and the sand's way to it.
    bed: Bed,
}

/// The share of a still grain's light that one in the air has along a streak of `long` px: the
/// longer the way in one shutter time, the less at each spot.
fn streak_light(long: f32) -> f32 {
    STREAK_W / (STREAK_W + SMEAR * long.max(HAZE))
}

/// Grain `i`'s own light round a mean of 1, `spread` each way.
fn own_light(i: usize, spread: f32) -> f32 {
    1.0 + spread * (2.0 * flight::own(i, 31) - 1.0)
}

/// The dash was hidden before this frame: a race began or ended, or `dt` holds a gap.
fn comes_back(was_on: bool, on: bool, dt: f32) -> bool {
    was_on != on || dt >= RESUME_DT
}

impl CymaticResonanceField {
    /// Builds the cluster: faces, the rendered hardware and the settled sand.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let mut sprites = Sprites::default();
        for (view, set) in ["cockpit", "hood"].iter().zip(sprites.plate.iter_mut()) {
            for (k, slot) in set.iter_mut().enumerate() {
                *slot = load(setup, &format!("plate_{view}_{k}.png"));
            }
        }
        for (view, sheet) in ["cockpit", "hood"].iter().zip(sprites.sand.iter_mut()) {
            *sheet = load(setup, &format!("sand_{view}.png"));
        }
        let grains = load_grains(setup);
        let t: &Tokens = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Inter Tight", 700, false).unwrap_or(display),
            speed: setup.fonts.find("Inter Tight", 600, false).unwrap_or(display),
            text: setup.fonts.find("Inter Tight", 600, false).unwrap_or(text),
            role_display: display,
        };
        let palette = Palette::family(t, FAMILY);
        Self {
            faces,
            sig: Signals::default(),
            palette,
            view: View::Cockpit,
            fresh: true,
            light: VirtualLight::new(t),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            lip: Lip::default(),
            hysteresis_rpm: t.rev_stages.hysteresis_rpm,
            warm: 0.0,
            hot: [palette.shift, tint::hot(palette.shift)],
            logo: Logo::default(),
            sprites,
            grains,
            bed: Bed::default(),
        }
    }

    /// The sand's colours: its own, and the ring's on the ends of the bars.
    fn tints(&self, pal: &Palette) -> Tints {
        let own = tint::mix(tint::cool(pal), self.hot[1], self.warm.clamp(0.0, 1.0));
        Tints::new(own, |k| self.lip.color(k, pal))
    }
}

impl Cluster for CymaticResonanceField {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let sig = *input.signals;
        let back = self.fresh || comes_back(self.sig.race_on, sig.race_on, input.dt);
        self.sig = sig;
        self.palette = apart(*input.palette, input.tokens);
        if self.hot[0] != self.palette.shift {
            self.hot = [self.palette.shift, tint::hot(self.palette.shift)];
        }
        self.view = input.view;
        if input.fonts.display != self.faces.role_display {
            self.faces.gear = input.fonts.display;
            self.faces.speed = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }

        self.lip
            .update(&sig, self.hysteresis_rpm, input.t, dt, input.limiter_style);
        let warm_to = if self.lip.held() { 1.0 } else { 0.0 };
        let step = dt / WARM_S;
        self.warm = if warm_to > self.warm {
            (self.warm + step).min(warm_to)
        } else {
            (self.warm - step).max(warm_to)
        };
        self.light.update(sig.g_lat, dt);
        self.speed.update(sig.speed);
        if back {
            // Built mid-race, or back from a pause: everything is where it belongs at once.
            self.gear.snap(sig.gear);
            self.warm = warm_to;
            self.fresh = false;
        }
        self.gear.update(sig.gear, 0.0, dt);
        self.bed.update(&self.grains, &sig, self.lip.held(), back, dt);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = geom(self.view);
        let pal = self.palette;
        if let Some(rect) = g.pane {
            pane::draw(p, rect, self.light.angle());
        }
        self.draw_plate(p, g, &pal);
        self.draw_sand(p, g, &pal);
        self.draw_lip(p, g, &pal);
        self.draw_readouts(p, g, &pal);
    }

    fn animating(&self) -> bool {
        self.bed.animating() || self.lip.animating() || self.gear.animating() || (self.warm > 0.0 && self.warm < 1.0)
    }

    /// The plate: the sand's colour follows its model there (F28 of issue 106).
    fn figure_zone(&self, layout: &Layout) -> Option<Rect> {
        let g = geom(layout.view);
        Some(Rect::from_center_size(
            g.plate_c,
            vec2(2.0 * g.a, 2.0 * g.a * g.tilt_cos),
        ))
    }
}

impl CymaticResonanceField {
    /// This view's rendered plate (with its lip), if it loaded.
    fn plate_set(&self, g: &Geom) -> &[Option<ImageId>; AZIMUTHS] {
        &self.sprites.plate[g.slot]
    }

    /// Rank 4: the rendered plate and its lip, seen at the view's tilt (or the fallback disc,
    /// squashed by the tilt).
    fn draw_plate(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let w = light_weights(self.light.angle());
        let rect = Rect::from_center_size(g.plate_c, g.plate_frame);
        if blend(p, self.plate_set(g), rect, &w) {
            return;
        }
        p.scoped(|p| {
            p.transform(&Affine::scale_xy(1.0, g.tilt_cos).then(&Affine::translate(g.plate_c)));
            // Fallback: a dark disc with a lit chamfer and a centre nut.
            let r = g.a;
            p.fill(
                &Shape::circle(Vec2::ZERO, r),
                pal.roles.ink.intensity(0.035).with_alpha(1.0),
            );
            p.fill(&Shape::ring(Vec2::ZERO, r - 3.0, 6.0), pal.roles.ink.intensity(0.16));
            p.fill(
                &Shape::circle(Vec2::ZERO, 30.0),
                pal.roles.ink.intensity(0.12).with_alpha(1.0),
            );
        });
    }

    /// Rank 4: the sand in the ring's light: the figure it left and the one it goes to, never both
    /// at once, and between them its grains on their way.
    fn draw_sand(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let tints = self.tints(pal);
        // First, for a picture adds its light: so a grain that flies by takes nothing from it.
        if self.bed.flight().moving() {
            self.draw_grains(p, g, &tints);
        }
        for (place, weight) in self.bed.flight().pictures() {
            self.draw_figure(p, g, place, &tints, weight);
        }
    }

    /// One settled figure at `weight`: its picture, or, while the sheets are missing, the grains
    /// that fly at a gear change lying still.
    fn draw_figure(&self, p: &mut Painter<'_>, g: &Geom, (k, lean): Place, tints: &Tints, weight: f32) {
        if weight <= 0.003 {
            return;
        }
        let Some(sheet) = self.sprites.sand[g.slot] else {
            for &grain in self.grains.of(k) {
                let at = lean.place(grain);
                let ink = tints.at(at).intensity(SAND_P95).fade(weight);
                p.fill(&Shape::circle(g.on_plate(at), 1.2), ink);
            }
            return;
        };
        p.scoped(|p| {
            p.transform(&Affine::scale_xy(lean.side(), 1.0).then(&Affine::translate(g.plate_c)));
            p.set_blend(BlendMode::Add);
            p.set_opacity(weight.min(1.0));
            let rect = Rect::from_center_size(Vec2::ZERO, sand::picture_size(g.a, g.tilt_cos));
            let mut paint = ImagePaint::new(sheet, rect);
            paint.uv = sand::uv(k, lean);
            // Past the picture's edge the sheet goes on with the next one.
            p.clip(rect, 0.0);
            let edge = Edge::new(g.a, g.tilt_cos);
            tints.pieces(|piece| {
                paint.tint = piece.tint;
                if piece.whole() {
                    return p.fill(&Shape::rect(rect), paint);
                }
                for side in [1.0, -1.0] {
                    let (corners, n) = edge.outline(&piece, side);
                    p.fill(&Shape::Polygon { points: &corners[..n] }, paint);
                }
            });
        });
    }

    /// The grains on their way, each the short streak that a shutter sees, and on top of them those
    /// that lie still: they are part of their figure's picture as soon as that shows. No bloom: the
    /// settled sand has none.
    fn draw_grains(&self, p: &mut Painter<'_>, g: &Geom, tints: &Tints) {
        let flight = self.bed.flight();
        if self.grains.of(flight.figure().0).is_empty() {
            return;
        }
        let up = (1.0 - g.tilt_cos * g.tilt_cos).sqrt();
        let seen = |i: usize, later: f32| {
            let (at, height) = flight.grain(i, later);
            (at, g.on_plate(at) - vec2(0.0, height * up))
        };
        // In the sand's own colour, for in the ring's a grain that flies by would be a red flash.
        // Solid, so that the light of streaks that cross does not add up.
        let air = tints.own().intensity(GRAIN_LIGHT);
        for i in (0..sand::POOL).filter(|&i| !flight.still(i)) {
            let [from, to] = [-0.5, 0.5].map(|half| seen(i, half * SHUTTER_S).1);
            let light = streak_light((to - from).length()) * own_light(i, AIR_SPREAD);
            p.fill(&Shape::line(from, to, STREAK_W), air.intensity(light));
        }
        let [old, new] = flight.pictures();
        let missing = 1.0 - old.1.max(new.1);
        if missing <= 0.003 {
            return;
        }
        for i in (0..sand::POOL).filter(|&i| flight.still(i)) {
            let (at, spot) = seen(i, 0.0);
            let ink = tints.at(at).intensity(GRAIN_LIGHT * own_light(i, SPREAD));
            p.fill(&Shape::line(spot, spot, STREAK_W), ink.fade(missing));
        }
    }

    /// Ranks 1 and 3: the lip ring (glass, printed red, ticks, then its light) and the numerals
    /// on its left arm.
    fn draw_lip(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let ring = g.ring();
        self.lip.draw_body(p, &ring, pal, self.plate_set(g)[0].is_none());
        self.lip.draw_light(p, &ring, pal);
        if g.num_cap > 0.0 {
            let style = TextStyle::new(self.faces.text, g.num_cap).align(Align::Center, VAlign::CapMiddle);
            let ink = |light: f32| at_luminance(pal.roles.ink, light);
            let gear = g.gear_box(self.gear.gear());
            self.lip
                .draw_numerals(p, &ring, &style, gear, [NUMERAL_LIT, NUMERAL_UNLIT].map(ink));
        }
    }

    /// Ranks 1, 2, 3 and 5: the gear, the speed and its unit, and the logo zone.
    fn draw_readouts(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        self.gear.draw(p, g.gear, self.faces.gear, g.gear_cap, pal);
        let digits = TextStyle::new(self.faces.speed, g.speed_cap)
            .paint(roles.ink)
            .align(Align::Right, VAlign::CapMiddle)
            .tracking(p.fonts().tabular_fit_tracking(self.faces.speed, 0.0))
            .tabular();
        p.number(g.speed, self.speed.value(), 3, &digits, None);
        let unit = TextStyle::new(self.faces.text, g.unit_cap)
            .paint(at_luminance(roles.ink, UNIT))
            .align(Align::Left, VAlign::Baseline);
        let word = match self.sig.unit {
            SpeedUnit::Mph => "mph",
            SpeedUnit::Kmh => "km/h",
        };
        p.text(g.unit(), word, &unit);
        let style = LogoStyle {
            tint: at_luminance(roles.ink, LOGO),
            text: at_luminance(roles.ink, LOGO).into(),
            cap: g.logo_cap,
            ..LogoStyle::new(self.faces.text)
        };
        logo::draw(p, g.logo, &self.logo, &style);
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(CymaticResonanceField::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::LimiterStyle;

    #[test]
    fn every_zone_stays_in_its_envelope() {
        for (g, env) in [
            (&COCKPIT, Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0)),
            (&HOOD, Rect::from_xywh(-880.0, -220.0, 1760.0, 400.0)),
        ] {
            let inside = |q: Vec2, what: &str| {
                assert!(env.contains(q), "{what} at {q:?} leaves {env:?}");
            };
            let ring = g.ring();
            // The lip ring at its sides, its front foot and its back top.
            inside(ring.foot(core::f32::consts::PI), "lip left");
            inside(ring.foot(0.0), "lip right");
            inside(ring.foot(core::f32::consts::FRAC_PI_2), "lip front");
            let back_top = ring.foot(-core::f32::consts::FRAC_PI_2) - vec2(0.0, g.lip_h + 12.0);
            inside(back_top, "lip back top");
            // The numerals outside the left arm: under its front and beside its left end.
            if g.num_cap > 0.0 {
                let (front, left) = (
                    ring.foot(core::f32::consts::FRAC_PI_2),
                    ring.foot(core::f32::consts::PI),
                );
                inside(
                    front + vec2(0.0, lip::NUMERAL_GAP + g.num_cap),
                    "numeral under the front",
                );
                inside(
                    left - vec2(lip::NUMERAL_GAP + 1.4 * g.num_cap, 0.0),
                    "numeral at the left",
                );
            }
            // The gear clears the lip's back, with air.
            assert!(
                g.gear.y + g.gear_cap * 0.5 + 10.0 < back_top.y + 12.0 - 2.0,
                "gear over the lip"
            );
            inside(g.gear - vec2(0.0, g.gear_cap * 0.5), "gear top");
            inside(g.logo.min, "logo");
            inside(g.logo.max, "logo");
            // The speed (three cells of 0.87 cap) stands clear of a gear of two digits and of the lip.
            let gear = g.gear_box(Gear::Forward(10));
            let speed_left = g.speed.x - 3.0 * 0.87 * g.speed_cap;
            assert!(speed_left > gear.max.x, "speed over the gear");
            assert!(g.logo.max.x < gear.min.x, "logo under the gear");
            let lip_top = |x: f32| {
                let x = (x - g.plate_c.x) / ring.r;
                ring.foot(-x.clamp(-1.0, 1.0).acos()).y - g.lip_h
            };
            assert!(
                g.speed.y + g.speed_cap * 0.5 + 10.0 < lip_top(speed_left),
                "speed on the lip"
            );
            // Its unit ("km/h" is 3.05 caps wide, and its p and slash hang 0.27 below the line).
            let unit = g.unit() + vec2(3.05, 0.27) * g.unit_cap;
            assert!(unit.x <= -g.logo.min.x + 0.5, "the unit ends at {}", unit.x);
            assert!(unit.y + 10.0 < lip_top(g.unit().x), "unit on the lip");
        }
    }

    /// From the lip's edge beside numeral `n` to its box.
    fn ring_gap(g: &Geom, limiter: f32, n: usize, area: &Rect) -> f32 {
        let phi = RingGeom::phi((n as f32 * 1000.0 - 800.0) / (limiter - 800.0), 1.0);
        let edge = g.ring().foot(phi) - vec2(0.0, if phi.sin() < 0.0 { g.lip_h } else { 0.0 });
        (edge - edge.max(area.min).min(area.max)).length()
    }

    #[test]
    fn the_numerals_of_any_engine_stay_clear_of_the_gear_and_of_each_other() {
        let g = &COCKPIT;
        for limiter in [
            4500.0, 7000.0, 8000.0, 8250.0, 8700.0, 9000.0, 11_200.0, 12_100.0, 18_000.0, 20_000.0,
        ] {
            let sig = Signals {
                rpm: 800.0,
                idle_rpm: 800.0,
                limiter_rpm: limiter,
                shift_rpm: limiter * 0.97,
                ..Signals::default()
            };
            let mut ring = Lip::default();
            ring.update(&sig, 120.0, 0.0, 1.0 / 60.0, LimiterStyle::Strobe);
            for gear in [Gear::Neutral, Gear::Forward(7), Gear::Forward(10)] {
                let shown: Vec<_> = ring.numerals(&g.ring(), g.num_cap, g.gear_box(gear)).collect();
                let free = |a: &Rect, b: &Rect| {
                    let both = a.intersect(b);
                    both.width() <= 0.0 || both.height() <= 0.0
                };
                assert!(
                    shown.iter().all(|(_, n)| free(n, &g.gear_box(gear))),
                    "{limiter} {gear:?}"
                );
                assert!(shown.windows(2).all(|w| free(&w[0].1, &w[1].1)), "{limiter} {shown:?}");
                // Enough of them to read the scale by, evenly counted.
                assert!(shown.len() >= 4 && shown.len() <= 10, "{limiter} {}", shown.len());
                let steps: Vec<_> = shown.windows(2).map(|w| w[1].0 - w[0].0).collect();
                assert!(steps.iter().all(|&s| s == steps[0]), "{limiter} {steps:?}");
                // Every numeral stands as far from the lip as the others.
                for (n, area) in &shown {
                    let gap = ring_gap(g, limiter, *n, area);
                    assert!((gap - lip::NUMERAL_GAP).abs() < 0.6, "{limiter} {n}: {gap}");
                }
            }
        }
    }

    #[test]
    fn the_hoods_pane_lies_under_everything_the_hood_shows() {
        assert!(COCKPIT.pane.is_none(), "the host draws the cockpit's");
        let (g, pane) = (&HOOD, HOOD.pane.unwrap());
        let ring = g.ring();
        let speed_top = g.speed - vec2(0.0, g.speed_cap * 0.5);
        for (mark, what) in [
            (ring.foot(core::f32::consts::PI), "lip left"),
            (ring.foot(0.0), "lip right"),
            (ring.foot(core::f32::consts::FRAC_PI_2), "lip front"),
            (g.gear - vec2(0.0, g.gear_cap * 0.5), "gear"),
            (speed_top, "speed"),
            (g.unit() + vec2(3.05 * g.unit_cap, 0.0), "unit"),
            (g.logo.min, "logo"),
            (g.logo.max, "logo"),
        ] {
            assert!(
                pane.expand(-20.0).contains(mark),
                "{what} at {mark:?} nears the edge of {pane:?}"
            );
        }
        // The reflection ends before the gear; only the corner of a "10" has a trace of it.
        let left = |gear| pane::reflection(pane, g.gear_box(gear).min);
        assert!(left(Gear::Neutral) <= 0.0 && left(Gear::Forward(10)) < 0.05);
        assert!(pane::reflection(pane, pane.min) > 0.9);
    }

    #[test]
    fn a_brand_near_the_rings_orange_gives_way_to_the_familys_blue() {
        let tokens = Tokens::default();
        let own = Palette::family(&tokens, FAMILY);
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/car_brands/car_brands.json");
        let cars = fh6_core::CarDatabase::load(std::path::Path::new(path)).unwrap();
        let (mut kept, mut gave_way) = (0, 0);
        for (ordinal, _) in cars.cars() {
            let brand = Palette::for_car(&tokens, &cars, ordinal, FAMILY);
            let pal = apart(brand, &tokens);
            assert_eq!(
                pal.shift, own.shift,
                "car {ordinal}: the ring's shift colour is the family's"
            );
            let c = pal.primary.to_oklch();
            let far = Oklch::hue_distance(c.h, pal.shift.to_oklch().h) >= APART;
            assert!(far || c.c < tint::NEUTRAL, "car {ordinal}: {c:?}");
            if pal.primary == brand.primary {
                kept += 1;
            } else {
                assert_eq!(pal.primary, own.primary, "car {ordinal}");
                gave_way += 1;
            }
        }
        assert!(kept > 0 && gave_way > 0, "{kept} kept, {gave_way} gave way");
        // The driver's own colours stay, whatever they are.
        let red = Palette::custom(&tokens, Color::rgb_u32(0xD5001C), Color::WHITE, own.shift, None);
        assert_eq!(apart(red, &tokens).primary, red.primary);
    }

    #[test]
    fn the_plate_frames_match_the_recipe() {
        // tools/asset-forge recipe `PlateView::frame_size`: lip wall 4, margin 20, plate 8 thick.
        for g in [&COCKPIT, &HOOD] {
            let sin = (1.0 - g.tilt_cos * g.tilt_cos).sqrt();
            let r = g.a + g.lip_dr + 2.0;
            let up = (g.lip_h / sin + 8.0) * sin;
            let h = (2.0 * (r * g.tilt_cos + up + 20.0)).ceil();
            assert_eq!(g.plate_frame, vec2(2.0 * (r + 20.0), h), "{:?}", g.slot);
        }
        assert_eq!((COCKPIT.slot, HOOD.slot), (0, 1));
    }

    #[test]
    fn the_limiter_light_follows_the_driver_and_holds_through_a_bounce() {
        let theme = fh6_core::ClusterTheme::CymaticResonanceField;
        let jewel = |d: &CymaticResonanceField, pal: &Palette| vec![d.lip.jewel(pal)];
        crate::no_gpu::assert_follows_the_limiter_style(theme, CymaticResonanceField::new, jewel);
        // Past the shift point the ring keeps its look while the engine bounces; how bright it is
        // there is `lip.rs`'s own test.
        let limiter_figure = std::cell::Cell::new(0_u32);
        let past_shift = |d: &CymaticResonanceField, pal: &Palette| {
            let look = d.lip.shifting() || d.lip.held();
            let on_it = d.bed.flight().figure().0 == sand::LIMITER;
            if d.lip.held() && on_it {
                limiter_figure.set(limiter_figure.get() + 1);
            }
            assert!(d.lip.held() || !on_it || d.bed.flight().moving());
            vec![d.lip.jewel(pal), look.then_some(pal.shift)]
        };
        crate::no_gpu::assert_holds_through_a_bounce(theme, CymaticResonanceField::new, past_shift);
        assert!(limiter_figure.get() > 60, "the limiter shows (2,2): {limiter_figure:?}");
        crate::no_gpu::assert_rev_light_stays_through_a_bounce(theme, CymaticResonanceField::new, |d| d.lip.level());
    }

    #[test]
    fn flying_sand_is_dimmer_than_sand_at_rest_and_flashes_nowhere() {
        let pal = Palette::family(&Tokens::default(), FAMILY);
        for warm in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let sand = tint::mix(tint::cool(&pal), tint::hot(pal.shift), warm);
            for long in [0.0, 2.0, 6.0, 12.0, 40.0, f32::NAN] {
                // The lightest grain. A step under 0.10 is no flash, and a colour with less than
                // four fifths of its light in red is no saturated red (WCAG 2.3.1).
                let c = sand.intensity(GRAIN_LIGHT * (1.0 + AIR_SPREAD) * streak_light(long));
                assert!(c.luminance() < 0.095, "{warm} {long} px: {}", c.luminance());
                assert!(c.r < 0.79 * (c.r + c.g + c.b), "{warm}: {c:?}");
            }
        }
        // A longer streak is dimmer, and nobody is lighter in the air than the darkest at rest.
        assert!(streak_light(40.0) < 0.5 * streak_light(0.0));
        assert!((1.0 + AIR_SPREAD) * streak_light(0.0) < 0.6 * (1.0 - SPREAD));
    }

    #[test]
    fn a_pause_is_a_return_and_a_slow_frame_is_not() {
        // The host caps the time after a pause at 0.1 s.
        assert!(comes_back(true, true, 0.1));
        assert!(comes_back(false, true, 0.016) && comes_back(true, false, 0.016));
        assert!(!comes_back(true, true, 0.05) && !comes_back(true, true, f32::NAN));
    }

    #[test]
    fn the_weights_follow_the_swing() {
        assert_eq!(light_weights(REST_DEG.to_radians()), [1.0, 0.0, 0.0]);
        assert_eq!(light_weights(f32::NAN), [1.0, 0.0, 0.0]);
    }
}
