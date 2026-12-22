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
//! back rim under the gear; steady in the shift colour from the shift point; on the limiter the
//! ring drops to half its light, the sand warms, and only the jewel at the seam strobes (`lip.rs`).
//!
//! Penpot: page `07 · CymaticResonanceField` (`42d77dd3-2dcc-80ca-8009-04e31f0e5578`), board
//! round r1.2 (rows y 14400 cockpit and 16800 hood).
//!
//! Zones (local 4K px round the view's anchor, y down):
//!
//! | Zone | Cockpit | Hood | Rank |
//! |---|---|---|---|
//! | Z1 gear (Exo 2 800) | cap 150 at (0, −205) | cap 110 at (0, −140) | 1 |
//! | Z1 lip ring (2 × 24 cells, meeting under the gear) | R a + 8, face 16 | R a + 8, face 13 | 1 |
//! | Z2 speed (Exo 2 300, tabular, right edge) | cap 112 at (570, −205) | cap 96 at (840, −10) | 2 |
//! | Z3 numerals (left arm, outside the lip) | cap 22 | none | 3 |
//! | Z4 plate and sand | a 560 at (0, 45), tilt 76° | a 500 at (0, 55), tilt 80° | 4 |
//! | Logo / custom name | 300 × 110 at (−420, −205) | 260 × 80 at (−700, −10) | 5 |
//! | Z5 micro-label (live mode, right edge) | (700, 215) | (860, 150) | 5 |
#[cfg(test)]
mod flight;
mod lip;
mod plate;
mod sand;

use crate::common::hero_gear::HeroGear;
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use fh6_kit::cluster::Setup;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::{
    vec2, Affine, Align, BlendMode, Cluster, Color, FontId, FontRole, FrameInput, Gear, ImageId, ImagePaint,
    LayerOptions, Layout, Logo, Painter, Palette, Rect, Shape, Signals, TextStyle, Tokens, VAlign, Vec2, View,
};
use lip::{Lip, RingGeom};
use sand::{Grains, Lean};
use std::path::PathBuf;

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
    /// Logo zone.
    logo: Rect,
    /// Micro-label: right edge and cap-middle y.
    micro: Vec2,
    /// Numeral cap height on the lip's left arm (0: no numerals).
    num_cap: f32,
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
    speed: vec2(570.0, -205.0),
    speed_cap: 112.0,
    unit_cap: 22.0,
    logo: Rect {
        min: vec2(-570.0, -260.0),
        max: vec2(-270.0, -150.0),
    },
    micro: vec2(700.0, 215.0),
    num_cap: 22.0,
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
    speed: vec2(840.0, -10.0),
    speed_cap: 96.0,
    unit_cap: 20.0,
    logo: Rect {
        min: vec2(-830.0, -50.0),
        max: vec2(-570.0, 30.0),
    },
    micro: vec2(860.0, 150.0),
    num_cap: 0.0,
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

/// A band change re-forms the sand over this long (s): a design time, about ten times faster
/// than real sand (RESEARCH.md §11, R3).
const REFORM_S: f32 = 0.3;
/// A gear change throws the sand for this long (s): take-off to landing.
const THROW_S: f32 = 0.12;
/// The throw's peak height (px of plate-normal travel).
const THROW_H: f32 = 34.0;
/// A frame at least this long (s) follows a gap: the host caps `dt` at 0.1 s and skips updates
/// while the dash is hidden for a menu or a pause. The sand then lies on its figure at once, as
/// on the first frame, and no throw is replayed.
const RESUME_DT: f32 = 0.09;
/// The figure's angle follows the felt lateral force when it forms: ±20° at 1 g.
const THETA_PER_G: f32 = 20.0;
/// The sand's colour: the ink leaning this far to the palette's primary. Its brightest glint has
/// this luminance; the pictures put the 95th percentile of the grains at two thirds of it, which
/// is the static cap of 0.20.
const SAND_HUE: f32 = 0.18;
const SAND_GLINT: f32 = 0.30;
const SAND_P95: f32 = 0.667;
/// On the limiter the sand warms toward the shift colour (same luminance), steadily: it eases
/// in and out over this long (s), so it never flashes.
const WARM_S: f32 = 0.25;
const WARM_HUE: f32 = 0.8;

/// The faces.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    label: FontId,
    numeral: FontId,
    wide: FontId,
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
    /// The sand's warmth on the limiter, 0..=1.
    warm: f32,
    logo: Logo,
    sprites: Sprites,
    /// The grains of every figure that fly at a gear change.
    grains: Grains,
    /// The hysteresis-held mode the rpm asks for.
    tuned: usize,
    /// The figure on the plate ([`plate::MODES`], then [`sand::LIMITER`]) and the one it re-forms
    /// or was thrown from.
    figure: usize,
    prev: usize,
    /// Re-form and throw progress (0..=1; 1 = done).
    reform: f32,
    throw: f32,
    /// The figure's angle, latched when it forms, and the previous figure's.
    lean: Lean,
    lean_prev: Lean,
    /// The gear the sand last formed under.
    last_gear: Gear,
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
            gear: setup.fonts.find("Exo 2", 800, false).unwrap_or(display),
            speed: setup.fonts.find("Exo 2", 300, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            numeral: setup
                .fonts
                .find("Barlow Semi Condensed", 600, false)
                .unwrap_or_else(|| setup.fonts.role(FontRole::Dial)),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        Self {
            faces,
            sig: Signals::default(),
            palette: Palette::family(t, FAMILY),
            view: View::Cockpit,
            fresh: true,
            light: VirtualLight::new(t),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            lip: Lip::default(),
            hysteresis_rpm: t.rev_stages.hysteresis_rpm,
            warm: 0.0,
            logo: Logo::default(),
            sprites,
            grains,
            tuned: 0,
            figure: 0,
            prev: 0,
            reform: 1.0,
            throw: 1.0,
            lean: Lean::default(),
            lean_prev: Lean::default(),
            last_gear: Gear::Neutral,
        }
    }

    /// The colour of the sand's brightest glint, warmed toward the shift colour on the limiter.
    fn sand_color(&self) -> Color {
        let cool = self
            .palette
            .roles
            .ink
            .lerp(self.palette.primary, SAND_HUE)
            .with_alpha(1.0);
        let c = cool.lerp(self.palette.shift.with_alpha(1.0), self.warm.clamp(0.0, 1.0) * WARM_HUE);
        lip::at_luminance(c, SAND_GLINT)
    }

    /// The screen spot of a grain that lies at `p` on the unit disc of a figure at `lean`.
    fn spot(g: &Geom, lean: Lean, p: [f32; 2]) -> Vec2 {
        let q = lean.place(p) * g.a;
        g.plate_c + vec2(q.x, q.y * g.tilt_cos)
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
        // The shift colour is the family's own, never the car brand's (limiter line 2).
        self.palette = input.palette.with_family_shift(input.tokens, FAMILY);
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

        // The angle a figure takes if it forms now.
        let lean = Lean::nearest(sig.g_lat.clamp(-1.0, 1.0) * THETA_PER_G);
        // The limiter has a figure of its own, which no rpm tunes.
        let held = self.lip.held();
        let figure = |tuned: usize| if held { sand::LIMITER } else { tuned };

        self.tuned = plate::step_mode(self.tuned, sig.rpm, sig.shift_rpm);
        if back {
            // Built mid-race, or back from a pause: the sand already lies on the figure the rpm
            // asks for.
            self.gear.snap(sig.gear);
            self.tuned = plate::mode_for(sig.rpm, sig.shift_rpm);
            self.figure = figure(self.tuned);
            self.prev = self.figure;
            self.lean = lean;
            self.lean_prev = lean;
            self.last_gear = sig.gear;
            self.warm = warm_to;
            (self.throw, self.reform) = (1.0, 1.0);
            self.fresh = false;
        }
        self.gear.update(sig.gear, 0.0, dt);
        let thrown = sig.gear != self.last_gear;
        if thrown {
            self.last_gear = sig.gear;
            self.tuned = plate::mode_for(sig.rpm, sig.shift_rpm);
        }
        let next = figure(self.tuned);
        // A gear change throws the sand: it takes off from the old figure and lands on the figure
        // the new rpm asks for. A band change re-forms it, once it lies still.
        if thrown || (next != self.figure && self.throw >= 1.0 && self.reform >= 1.0) {
            self.prev = self.figure;
            self.lean_prev = self.lean;
            self.figure = next;
            self.lean = lean;
            (self.throw, self.reform) = if thrown { (0.0, 1.0) } else { (1.0, 0.0) };
        }
        self.reform = (self.reform + dt / REFORM_S).min(1.0);
        self.throw = (self.throw + dt / THROW_S).min(1.0);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = geom(self.view);
        let pal = self.palette;
        self.draw_plate(p, g, &pal);
        self.draw_sand(p, g);
        self.draw_lip(p, g, &pal);
        self.draw_readouts(p, g, &pal);
    }

    fn animating(&self) -> bool {
        self.reform < 1.0
            || self.throw < 1.0
            || self.lip.animating()
            || self.gear.animating()
            || (self.warm > 0.0 && self.warm < 1.0)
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

    /// Rank 4: the sand. A re-form fades the old figure into the new one (light added, so a
    /// grain both share keeps its light); a throw lifts every grain off the old figure and sets
    /// it down on the new one.
    fn draw_sand(&self, p: &mut Painter<'_>, g: &Geom) {
        let sand = self.sand_color();
        if self.throw < 1.0 {
            let t = self.throw;
            self.draw_figure(p, g, self.prev, self.lean_prev, sand, 1.0 - (t / 0.15).min(1.0));
            self.draw_figure(p, g, self.figure, self.lean, sand, ((t - 0.6) / 0.4).clamp(0.0, 1.0));
            self.draw_spray(p, g, sand, t);
        } else if self.reform < 1.0 {
            let k = self.reform;
            self.draw_figure(p, g, self.prev, self.lean_prev, sand, 1.0 - k);
            self.draw_figure(p, g, self.figure, self.lean, sand, k);
        } else {
            self.draw_figure(p, g, self.figure, self.lean, sand, 1.0);
        }
    }

    /// One settled figure at `weight`: its picture, or, while the sheets are missing, the grains
    /// that fly at a gear change lying still.
    fn draw_figure(&self, p: &mut Painter<'_>, g: &Geom, k: usize, lean: Lean, sand: Color, weight: f32) {
        if weight <= 0.003 {
            return;
        }
        let Some(sheet) = self.sprites.sand[g.slot] else {
            let ink = sand.intensity(SAND_P95).fade(weight);
            for &grain in self.grains.of(k) {
                p.fill(&Shape::circle(Self::spot(g, lean, grain), 1.2), ink);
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
            paint.tint = sand;
            p.fill(&Shape::rect(rect), paint);
        });
    }

    /// The thrown grains in flight: each leaves its place on the old figure and lands on the new
    /// one, on a ballistic arc normal to the plate.
    fn draw_spray(&self, p: &mut Painter<'_>, g: &Geom, sand: Color, t: f32) {
        let lift = 4.0 * THROW_H * t * (1.0 - t) * (1.0 - g.tilt_cos * g.tilt_cos).sqrt();
        p.layer(LayerOptions::bloom(), |p| {
            for (&from, &to) in self.grains.of(self.prev).iter().zip(self.grains.of(self.figure)) {
                let (s0, s1) = (Self::spot(g, self.lean_prev, from), Self::spot(g, self.lean, to));
                let at = s0 + (s1 - s0) * t - vec2(0.0, lift);
                p.fill(&Shape::circle(at, 1.4), sand);
            }
        });
    }

    /// Ranks 1 and 3: the lip ring (glass, printed red, ticks, then its light) and the numerals
    /// on its left arm.
    fn draw_lip(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let ring = g.ring();
        self.lip.draw_body(p, &ring, pal, self.plate_set(g)[0].is_none());
        self.lip.draw_light(p, &ring, pal);
        if g.num_cap > 0.0 {
            let style = TextStyle::new(self.faces.numeral, g.num_cap).align(Align::Center, VAlign::CapMiddle);
            self.lip
                .draw_numerals(p, &ring, &style, pal.roles.ink_muted, pal.roles.ink_label);
        }
    }

    /// Ranks 1, 2 and 5: the gear, the speed and its unit, the logo zone and the live mode.
    fn draw_readouts(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        self.gear.draw(p, g.gear, self.faces.gear, g.gear_cap, pal);
        let digits = TextStyle::new(self.faces.speed, g.speed_cap)
            .paint(roles.ink)
            .align(Align::Right, VAlign::CapMiddle)
            .tabular();
        p.number(g.speed, self.speed.value(), 3, &digits, None);
        let unit = TextStyle::new(self.faces.label, g.unit_cap)
            .paint(roles.ink_label)
            .tracking(0.12)
            .align(Align::Right, VAlign::CapTop);
        p.text(
            vec2(g.speed.x, g.speed.y + g.speed_cap * 0.5 + 22.0),
            self.sig.unit.label(),
            &unit,
        );
        let style = LogoStyle {
            tint: roles.ink_label,
            text: roles.ink_label.into(),
            cap: g.unit_cap * 1.3,
            ..LogoStyle::new(self.faces.wide)
        };
        logo::draw(p, g.logo, &self.logo, &style);
        let micro = TextStyle::new(self.faces.label, 18.0)
            .paint(roles.ink_label)
            .tracking(0.12)
            .align(Align::Right, VAlign::CapMiddle);
        p.text(g.micro, sand::label(self.figure), &micro);
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(CymaticResonanceField::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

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
            // The numerals outside the left arm.
            if g.num_cap > 0.0 {
                let gap = 22.0 + g.num_cap * 0.6 + g.num_cap * 0.5;
                for phi in [core::f32::consts::FRAC_PI_2, core::f32::consts::PI] {
                    inside(ring.foot(phi) + ring.normal(phi) * gap, "numeral");
                }
            }
            // The gear clears the lip's back, with air.
            assert!(
                g.gear.y + g.gear_cap * 0.5 + 10.0 < back_top.y + 12.0 - 2.0,
                "gear over the lip"
            );
            inside(g.gear - vec2(0.0, g.gear_cap * 0.5), "gear top");
            inside(g.logo.min, "logo");
            inside(g.logo.max, "logo");
            inside(g.micro, "micro-label");
        }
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
            if d.lip.held() && d.figure == sand::LIMITER {
                limiter_figure.set(limiter_figure.get() + 1);
            }
            assert!(d.lip.held() || d.figure != sand::LIMITER || d.reform < 1.0);
            vec![d.lip.jewel(pal), look.then_some(pal.shift)]
        };
        crate::no_gpu::assert_holds_through_a_bounce(theme, CymaticResonanceField::new, past_shift);
        assert!(limiter_figure.get() > 60, "the limiter shows (2,2): {limiter_figure:?}");
        crate::no_gpu::assert_rev_light_stays_through_a_bounce(theme, CymaticResonanceField::new, |d| d.lip.level());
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
