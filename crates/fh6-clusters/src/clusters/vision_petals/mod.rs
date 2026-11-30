//! Vision Petals (`ClusterTheme::VisionPetals`), catalog row 51: a flower of clear sapphire
//! petals, one for each gear. Abstract category, Liquid Glass family, cockpit.
//!
//! The figure is Apple's breathing flower (the Breathe animation of Apple Watch; `RESEARCH.md`
//! §1 and §11): equal circles that open from one disc into a rosette, turning as they open. Here
//! the revs do the breathing and the flower has as many petals as the gear engaged. Every petal
//! is a real optical object (`fh6_kit::OpticalGlass`, `docs/specs/optics.md`): clear sapphire
//! over a pool of light, so where petals overlap the glass is deeper and passes less light.
//! Board: Penpot page `07 · VisionPetals`.
//!
//! **The model** (CATALOG.md, "Real geometry and maths"): petal i of N has its centre at
//! `C + d (cos φ_i, sin φ_i)`, `φ_i = base − i · p − p · d / R` (kit angles, clockwise from 3
//! o'clock, so the turn is anticlockwise on the screen), with the pitch `p = 360° / N`, `base`
//! −90° (up; +90° in reverse) and the opening `d = R · clamp((rpm − idle) / (shift − idle), 0, 1)`.
//! At the shift point every petal passes through the middle; the flower has turned by exactly one
//! pitch, so it ends on its own symmetry. Light under k petals is
//! `B (1 − R₀)^k (1 − k (1 − T₁))` (optics.md §8, "Stacked floating pieces").
//!
//! Zone table (local 4K px round the cockpit anchor; y down):
//!
//! | Zone | Outline | Centre | Size | Glass (rise / edge / base) | Holds |
//! |---|---|---|---|---|---|
//! | Flower | N discs | d from (0, −10) | R 100 | dome 26 / whole / 10 (a shallow lens) | rank 4: the pool of light under it, its 1000 rpm rings |
//! | Core | disc | (0, −10) | r 80, black 0.92 | – | the base of rank 1 |
//! | Gear lens | disc | (0, −10) | r 86 | dome 30 / whole / 10, second layer | rank 1: the gear, cap 104 (two characters 80), seen about 1.1 times larger |
//! | Beads | 10 discs | y −298, x −315..315, step 70 | r 13 | dome 13 / whole / 4 | rank 1: the shift lights, outside-in |
//! | Limit ring | arc | r 250 round (0, −10), 150° to 390° | 6 wide | – | rank 3: the rpm fill from idle, the redline, a tick per 1000 rpm outside it, numerals at r 228 inside it, ×1000 at (0, 222) |
//! | Speed | text | right edge x 600, y −10 | cap 96 | – | rank 2: tabular speed, its unit under it, the rpm readout |
//! | G lens | disc | (−480, −10) | r 56 | dome 28 / whole / 12 | rank 4: the G light (felt force) |
//! | Logo zone | rect | (−480, 124) | 240 × 48 | – | rank 5: the car's logo, else the brand or the custom name |
//!
//! Draw order: the limit ring and its numerals; the pool of light under the flower, its 1000 rpm
//! rings and the petals' undersides (multiplies); on the limiter the edge light under every
//! petal's rim; the bead lights; the G light; then one glass layer with the petals, the beads and
//! the G lens; then the black core and the gear; then the gear lens alone in a second glass layer
//! (at the shift point every petal rim runs through the middle, so the gear has a lens of its
//! own); last the speed, the labels and the logo, which no glass covers.
//!
//! Signature moments:
//! - **Bloom:** the opening follows the rpm (a 60 rpm backlash, then the tokens' ribbon spring with
//!   feed-forward), so the flower opens and turns as the revs climb and closes back on a lift.
//! - **Limiter:** d is clamped at R, so the figure holds still (the held breath); only the beads
//!   strobe (10 Hz, `common::ShiftLights`, on their own clock that starts lit); a steady edge light
//!   in the `shift` colour runs under every petal's rim.
//! - **Upshift:** the pitch moves from 360°/(N − 1) to 360°/N on the `snap` spring. The new petal
//!   starts exactly on petal 0, its neighbour across the ring, and unfolds from it while the revs
//!   drop and the flower closes by a quarter to two fifths. A downshift folds the last petal back
//!   into petal 0.
//! - **Light:** one rig. Lateral G swings it up to 25°, acceleration leans the key light 6° per
//!   g; lateral G also shears the two petal depths by 2 and 4 px per g. The core and gear stay put.
//! - **Show:** the glass grows in over 200 ms (`OpticalGlass::materialize`), never its opacity.
//! - **Reduced flash:** the strobe becomes the 2 Hz breath.
//!
//! Telemetry: rpm (current, idle, maximum), the tokens' shift point, gear, throttle, speed,
//! acceleration and body slip (from local velocity). Nothing is synthesised.
use crate::clusters::liquid_glass::{aim_studio, studio_glass};
use crate::common::hero_gear::HeroGear;
use crate::common::shift::LimiterCue;
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use fh6_kit::cluster::Setup;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::optics::{absorption_coefficient, normal_reflectance};
use fh6_kit::{
    deg, vec2, Align, BlendMode, Bloom, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gear, Glow, Gradient, Hysteresis,
    ImageId, LayerOptions, Layout, Logo, OpticalGlass, Painter, Palette, Piece, Rect, Shape, Signals, Smoothed, Spring,
    Strobe, Stroke, TextStyle, Tokens, Tween, VAlign, Vec2, View,
};

/// Most petals (tenth gear).
const MAX_PETALS: usize = 10;
/// Shift-light beads.
const BEADS: usize = 10;
/// Most ticks on the limit ring (one per 1000 rpm).
const MAX_TICKS: usize = 21;
/// Opacity (linear) of the black core under the gear.
const CORE_ALPHA: f32 = 0.92;
/// Lateral or longitudinal G at which the light rig, the shear and the G light reach their limits.
const G_LIMIT: f32 = 1.5;
/// Shear of the near and far petal depths per g of lateral acceleration (px).
const SHEAR_PX_PER_G: [f32; 2] = [2.0, 4.0];
/// Width of the opening's backlash (rpm): wider than the engine's bounce on the limiter, so the
/// flower holds still there; a pull is followed at most 30 rpm behind.
const REV_BAND: f32 = 60.0;
/// The pool of light under the flower: its floor and what the throttle adds, as intensity of the
/// palette's primary at the middle; the rim of the pool keeps `POOL_EDGE` of the middle.
const POOL_FLOOR: f32 = 0.30;
const POOL_GAIN: f32 = 0.45;
const POOL_EDGE: f32 = 0.55;
/// Light the 1000 rpm rings in the pool keep (a multiply), and their width (px).
const RING_KEEP: f32 = 0.45;
const RING_PX: f32 = 2.0;
/// The edge light under every petal's rim on the limiter: its radius inside the outline (px; the
/// bevel bends it out to the rim), width and brightness.
const EDGE_INSET: f32 = 14.0;
const EDGE_PX: f32 = 3.0;
const EDGE_LEVEL: f32 = 0.85;
/// Share of the shift colour's light the beads keep in the strobe's dark phase.
/// The rank-1 lights' bloom: threshold and intensity (the tokens' are 0.7 and 0.8).
const QUIET_BLOOM: (f32, f32) = (0.75, 0.35);
/// Share of the key light the clear gear lens keeps: its glint stays off the numeral's strokes.
const LENS_KEY_SHARE: f32 = 0.35;
const STROBE_FLOOR: f32 = 0.2;
/// Added to the strobe's clock (s), so a phase edge that falls on a frame lands the same way
/// every time (the pilot's `STROBE_LEAD`).
const STROBE_LEAD: f32 = 1e-4;
/// Pitch (degrees) within which a folding petal is taken out.
const FOLD_DONE_DEG: f32 = 0.5;
/// The brightest a part that never changes may show on black, as relative luminance (tokens
/// `motion.idle.staticLumaMaxPct`; 4.8:1 on black at 0.19).
const STATIC_LUMA: f32 = 0.19;
/// Brightness of the rpm readout and the tach numerals as a share of the ink.
const DATA_LEVEL: f32 = 0.86;
/// Smallest cap height of a label (px): about 16 arcmin at 1.5 m on the 55-inch panel.
const MIN_CAP: f32 = 22.0;
/// How far the rpm readout's raw input must move before its digits change (rpm).
const RPM_HOLD: f32 = 100.0;
/// Shortest arc worth drawing (px along the ring).
const MIN_ARC_PX: f32 = 1.0;

/// Geometry of the cockpit view (local 4K px round the anchor): the zone table above, as data.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    center: Vec2,
    petal_r: f32,
    /// Each petal is a shallow dome (a lens): its rise at the middle, and the glass under its rim.
    petal_rise: f32,
    petal_base: f32,
    core_r: f32,
    lens_r: f32,
    lens_rise: f32,
    lens_base: f32,
    gear_cap: f32,
    gear_cap_two: f32,
    bead_y: f32,
    bead_x0: f32,
    bead_step: f32,
    bead_r: f32,
    bead_light_r: f32,
    ring_r: f32,
    ring_w: f32,
    ring_start_deg: f32,
    ring_sweep_deg: f32,
    tick_in: f32,
    tick_out: f32,
    /// The numerals sit inside the ring, between it and the open flower.
    numeral_r: f32,
    numeral_cap: f32,
    /// The scale's unit (×1000) under the flower.
    scale_label_y: f32,
    speed_right: f32,
    speed_y: f32,
    speed_cap: f32,
    unit_y: f32,
    rpm_y: f32,
    rpm_cap: f32,
    g_lens: Vec2,
    g_lens_r: f32,
    g_label_y: f32,
    logo: Vec2,
    logo_size: Vec2,
}

const COCKPIT: Geom = Geom {
    center: vec2(0.0, -10.0),
    petal_r: 100.0,
    petal_rise: 26.0,
    petal_base: 10.0,
    core_r: 80.0,
    lens_r: 86.0,
    lens_rise: 30.0,
    lens_base: 10.0,
    gear_cap: 104.0,
    gear_cap_two: 80.0,
    bead_y: -298.0,
    bead_x0: -315.0,
    bead_step: 70.0,
    bead_r: 13.0,
    bead_light_r: 9.5,
    ring_r: 250.0,
    ring_w: 6.0,
    ring_start_deg: 150.0,
    ring_sweep_deg: 240.0,
    tick_in: 257.0,
    tick_out: 267.0,
    numeral_r: 228.0,
    numeral_cap: 22.0,
    scale_label_y: 222.0,
    speed_right: 600.0,
    speed_y: -10.0,
    speed_cap: 96.0,
    unit_y: 68.0,
    rpm_y: 124.0,
    rpm_cap: 34.0,
    g_lens: vec2(-480.0, -10.0),
    g_lens_r: 56.0,
    g_label_y: 68.0,
    logo: vec2(-480.0, 124.0),
    logo_size: vec2(240.0, 48.0),
};

impl Geom {
    fn bead_center(&self, i: usize) -> Vec2 {
        vec2(self.bead_x0 + self.bead_step * i as f32, self.bead_y)
    }

    fn logo_zone(&self) -> Rect {
        Rect::from_center_size(self.logo, self.logo_size)
    }
}

fn geom(_view: View) -> &'static Geom {
    // The catalog lists this dash for the cockpit only; the hood and chase views draw the same
    // layout round their own anchor.
    &COCKPIT
}

/// The opening as a share of the petal radius: `(rpm − idle) / (shift − idle)`, clamped to
/// `0..=1`; 0 when the span is not positive or a value is not a number.
#[must_use]
fn opening(rpm: f32, idle: f32, shift: f32) -> f32 {
    let span = shift - idle;
    if span.is_nan() || span <= 0.0 {
        return 0.0;
    }
    let f = (rpm - idle) / span;
    if f.is_finite() {
        f.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// The petals a gear shows and the direction the first one points (kit degrees): forward gear n
/// gives n petals pointing up, reverse one petal pointing down, neutral the closed disc.
#[must_use]
fn petals_of(gear: Gear) -> (usize, f32) {
    match gear {
        Gear::Forward(n) => (usize::from(n).clamp(1, MAX_PETALS), -90.0),
        Gear::Reverse => (1, 90.0),
        Gear::Neutral => (1, -90.0),
    }
}

/// Centre of petal `i`: the model of the module docs, with the pitch `pitch_deg`, the opening `f`
/// (share of R) and the first petal's direction `base_deg`.
#[must_use]
fn petal_center(g: &Geom, i: usize, pitch_deg: f32, f: f32, base_deg: f32) -> Vec2 {
    let a = base_deg - pitch_deg * i as f32 - pitch_deg * f;
    Vec2::polar(g.center, g.petal_r * f, deg(a))
}

/// The light a stack of `k` petals passes (optics.md §8, "Stacked floating pieces"): the
/// undersides multiply by `1 − R₀` each, the tops add their change of the scene.
#[cfg(test)]
#[must_use]
fn stack_transmission(k: u32, r0: f32, top: f32) -> f32 {
    let k_f = k as f32;
    (1.0 - r0).powi(k as i32) * (1.0 - k_f * (1.0 - top)).max(0.0)
}

/// `ink` dimmed so that it shows at [`STATIC_LUMA`] on black; never brightens. It scales the
/// light and keeps the coverage (the overlay composites coverage in encoded space).
fn static_ink(ink: Color) -> Color {
    let seen = ink.luminance() * ink.a.clamp(0.0, 1.0);
    if seen > STATIC_LUMA {
        ink.intensity(STATIC_LUMA / seen)
    } else {
        ink
    }
}

/// `held` moved just far enough that `raw` lies within half of `band` of it (a backlash). A
/// reading that is not a number keeps it.
fn backlash(held: f32, raw: f32, band: f32) -> f32 {
    if raw.is_finite() {
        held.clamp(raw - band * 0.5, raw + band * 0.5)
    } else {
        held
    }
}

/// A soft bloom for the rank-1 lights (the beads, the gear on the limiter): only their cores
/// bloom, gently, so the halo stays inside the envelope.
fn quiet_bloom() -> LayerOptions {
    LayerOptions {
        bloom: Some(Bloom {
            threshold: QUIET_BLOOM.0,
            intensity: QUIET_BLOOM.1,
        }),
        ..LayerOptions::default()
    }
}

/// `x / G_LIMIT` clamped to −1..=1; 0 when not a number.
fn g_share(x: f32) -> f32 {
    if x.is_finite() {
        (x / G_LIMIT).clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

/// The petals' count and pitch: the pitch moves between gears on the `snap` spring, and a
/// petal that folds away on a downshift stays drawn until it has reached petal 0.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Petals {
    /// Petals drawn this frame (the target count, plus one while it folds away).
    present: usize,
    /// The count the gear asks for.
    target: usize,
    /// Direction of petal 0 (kit degrees).
    base: f32,
    /// The pitch between neighbours (degrees).
    pitch: Spring,
}

impl Petals {
    fn new(tokens: &Tokens) -> Self {
        Self {
            present: 1,
            target: 1,
            base: -90.0,
            pitch: Spring::new(tokens.springs.snap, 360.0),
        }
    }

    fn target_pitch(&self) -> f32 {
        360.0 / self.target.max(1) as f32
    }

    /// Shows `gear` at once (a cluster built mid-race, a jump of more than one gear).
    fn snap(&mut self, gear: Gear) {
        let (n, base) = petals_of(gear);
        self.present = n;
        self.target = n;
        self.base = base;
        self.pitch.reset(self.target_pitch());
    }

    fn update(&mut self, gear: Gear, dt: f32) {
        let (n, base) = petals_of(gear);
        if n != self.target || base != self.base {
            let one_step = n.abs_diff(self.target) == 1 && base == self.base;
            if one_step {
                // Up: the new petal starts on petal 0 (the pitch is still the old one). Down: the
                // last petal stays until it has folded back onto petal 0.
                self.present = self.present.max(n).max(self.target);
                self.target = n;
            } else {
                self.snap(gear);
            }
        }
        self.pitch.update(self.target_pitch(), dt);
        if self.present > self.target && (self.pitch.value() - self.target_pitch()).abs() < FOLD_DONE_DEG {
            self.present = self.target;
            self.pitch.reset(self.target_pitch());
        }
    }

    fn animating(&self) -> bool {
        self.present != self.target || !self.pitch.settled(self.target_pitch(), 0.01)
    }
}

/// The beads' lights: `common::ShiftLights` run on the strip's own clock, which starts at the
/// shift point (the pilot's `Strip`).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Strip {
    lights: ShiftLights,
    since: Option<f32>,
    calm: bool,
}

impl Strip {
    fn new() -> Self {
        Self {
            lights: ShiftLights::new(BEADS as u32),
            since: None,
            calm: false,
        }
    }

    fn update(&mut self, sig: &Signals, palette: &Palette, dt: f32, reduced_flash: bool) {
        let over = sig.shift_fraction >= 1.0;
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        self.since = match (over, self.since) {
            (false, _) => None,
            (true, None) => Some(0.0),
            (true, Some(t)) => Some((t + dt).rem_euclid(1.0)),
        };
        self.calm = reduced_flash;
        self.lights.update(sig, palette, self.clock(), dt, reduced_flash);
    }

    fn clock(&self) -> f32 {
        self.since.map_or(0.0, |t| t + STROBE_LEAD)
    }

    fn over_shift(&self) -> bool {
        self.lights.over_shift()
    }

    fn animating(&self) -> bool {
        self.lights.animating()
    }

    /// The light under bead `i` this frame (past the shift point the dark phase keeps
    /// [`STROBE_FLOOR`] of the shift colour).
    fn light(&self, i: usize, pal: &Palette) -> Option<Color> {
        if !self.lights.over_shift() {
            return self.lights.color_of(i, pal);
        }
        let level = if self.calm {
            Strobe::breath(self.clock()).max(STROBE_FLOOR)
        } else if self.lights.color_of(i, pal).is_some() {
            1.0
        } else {
            STROBE_FLOOR
        };
        Some(pal.shift.intensity(level))
    }
}

/// The faces this cluster sets (resolved once; a user display font replaces the numerals).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    metric: FontId,
    label: FontId,
    wide: FontId,
    role_display: FontId,
}

/// The Vision Petals cluster.
#[derive(Debug, Clone)]
pub struct VisionPetals {
    faces: Faces,
    sig: Signals,
    palette: Palette,
    view: View,
    /// This frame's glass for the petals, beads and G lens (the token material, leaning to the
    /// palette's hue), and the clear glass of the gear lens.
    glass: OpticalGlass,
    clear: OpticalGlass,
    /// `1 − R₀` of the glass: what a petal's underside passes.
    underside: f32,
    environment: Option<ImageId>,
    light: VirtualLight,
    lean: [Spring; 2],
    lean_target: [f32; 2],
    /// The opening (share of R) and its target.
    open: Spring,
    open_target: f32,
    /// The rpm the opening follows: the raw rpm through a `REV_BAND` backlash.
    rev_rpm: f32,
    petals: Petals,
    /// Shear of the two petal depths (px).
    shear: [Spring; 2],
    shear_target: [f32; 2],
    /// The level of the pool of light.
    pool: Spring,
    pool_target: f32,
    gear: HeroGear,
    speed: TabularSpeed,
    rpm_held: Hysteresis,
    rpm_shown: i64,
    strip: Strip,
    cue: LimiterCue,
    spot: [Spring; 2],
    spot_target: [f32; 2],
    defocus: Smoothed<f32>,
    show: Tween,
    fresh: bool,
    logo: Logo,
    label_cap: f32,
    tracking: f32,
}

impl VisionPetals {
    /// Builds the cluster: faces, springs and its studio environment
    /// (`assets/clusters/vision_petals/studio_env.png`). Without the file it uses the kit's
    /// analytic studio, which has the same lights in the same places.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let environment = load_asset(setup, "studio_env.png");
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "liquidGlass");
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 700, false).unwrap_or(display),
            speed: setup.fonts.find("Saira", 500, false).unwrap_or(display),
            metric: setup.fonts.find("Saira", 400, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        let glass = t.optical_glass(&palette);
        let mut show = Tween::new(t.durations.materialize);
        show.restart();
        Self {
            faces,
            sig: Signals::default(),
            palette,
            view: View::Cockpit,
            glass,
            clear: glass,
            underside: 1.0 - normal_reflectance(glass.ior[1]),
            environment,
            light: VirtualLight::new(t),
            lean: [Spring::new(t.springs.light, 0.0), Spring::new(t.springs.light, 0.0)],
            lean_target: [0.0; 2],
            open: Spring::new(t.springs.ribbon, 0.0),
            open_target: 0.0,
            rev_rpm: 0.0,
            petals: Petals::new(t),
            shear: [Spring::new(t.springs.g_ball, 0.0), Spring::new(t.springs.g_ball, 0.0)],
            shear_target: [0.0; 2],
            pool: Spring::new(t.springs.fast, POOL_FLOOR),
            pool_target: POOL_FLOOR,
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            rpm_held: Hysteresis::new(0.0, RPM_HOLD),
            rpm_shown: 0,
            strip: Strip::new(),
            cue: LimiterCue::new(),
            spot: [Spring::new(t.springs.g_ball, 0.0), Spring::new(t.springs.g_ball, 0.0)],
            spot_target: [0.0; 2],
            defocus: Smoothed::new(0.0, 0.12),
            show,
            fresh: true,
            logo: Logo::default(),
            label_cap: (t.type_scale.unit * 1.2).max(MIN_CAP),
            tracking: t.type_scale.label_tracking,
        }
    }

    /// How far the glass has materialised (0..=1, eased out).
    fn shown(&self) -> f32 {
        let k = 1.0 - self.show.progress();
        1.0 - k * k * k
    }

    /// The opening target for this frame's signals: neutral has no petals to part.
    fn open_target_of(sig: &Signals, rpm: f32) -> f32 {
        if matches!(sig.gear, Gear::Neutral) {
            0.0
        } else {
            opening(rpm, sig.idle_rpm, sig.shift_rpm)
        }
    }
}

/// Loads one of this cluster's assets, when the assets folder is known and holds it.
fn load_asset(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join("vision_petals").join(name);
    if !path.is_file() {
        tracing::debug!(path = %path.display(), "no Vision Petals asset: drawing the fallback");
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            tracing::warn!(asset = name, %error, "a Vision Petals asset did not load");
            None
        }
    }
}

impl Cluster for VisionPetals {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let sig = *input.signals;
        if sig.race_on && !self.sig.race_on && !self.show.running() {
            self.show.restart();
        }
        self.sig = sig;
        self.palette = *input.palette;
        self.view = input.view;
        if input.fonts.display != self.faces.role_display {
            self.faces.gear = input.fonts.display;
            self.faces.speed = input.fonts.display;
            self.faces.metric = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }

        // The opening follows the rpm through a backlash, then the ribbon spring with
        // feed-forward while the backlash moves.
        let was_rpm = self.rev_rpm;
        self.rev_rpm = if self.fresh && sig.rpm.is_finite() {
            sig.rpm
        } else {
            backlash(self.rev_rpm, sig.rpm, REV_BAND)
        };
        self.open_target = Self::open_target_of(&sig, self.rev_rpm);
        let span = (sig.shift_rpm - sig.idle_rpm).max(1.0);
        let rate = if self.rev_rpm == was_rpm || !sig.rpm_rate.is_finite() {
            0.0
        } else {
            sig.rpm_rate
        };
        self.open.update_tracking(self.open_target, rate / span, dt);

        self.strip.update(&sig, &self.palette, dt, input.reduced_flash);
        self.cue.update(self.strip.over_shift(), 0.25, dt);
        if self.fresh {
            self.gear.snap(sig.gear);
            self.petals.snap(sig.gear);
            self.open.reset(self.open_target);
            self.fresh = false;
        }
        self.gear.update(sig.gear, self.cue.held(), dt);
        self.petals.update(sig.gear, dt);
        self.show.update(dt);
        self.speed.update(sig.speed);
        let held = self.rpm_held.update(sig.rpm) as f32;
        self.rpm_shown = ((held / 100.0).round() * 100.0).clamp(0.0, 99_900.0) as i64;

        // The pool of light follows the throttle.
        let throttle = if sig.throttle.is_finite() {
            sig.throttle.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.pool_target = POOL_FLOOR + POOL_GAIN * throttle;
        self.pool.update(self.pool_target, dt);

        // Felt force: accelerating right pushes the petals and the G light left.
        let lat = g_share(sig.g_lat);
        let long = g_share(sig.g_long);
        for (k, px) in SHEAR_PX_PER_G.iter().enumerate() {
            self.shear_target[k] = -lat * G_LIMIT * px;
            self.shear[k].update(self.shear_target[k], dt);
        }
        let reach = geom(self.view).g_lens_r * 0.5;
        self.spot_target = [-lat * reach, long * reach];
        self.spot[0].update(self.spot_target[0], dt);
        self.spot[1].update(self.spot_target[1], dt);
        let slip = if sig.slip_deg.is_finite() {
            ((sig.slip_deg.abs() - 3.0) / 15.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.defocus.update(slip * slip * (3.0 - 2.0 * slip), dt);

        // The light rig: lateral G swings it, acceleration leans the key light.
        let op = &input.tokens.optics;
        self.light.update(sig.g_lat, dt);
        self.lean_target = [long * G_LIMIT * op.tilt_per_g, lat * G_LIMIT * op.tilt_per_g];
        self.lean[0].update(self.lean_target[0], dt);
        self.lean[1].update(self.lean_target[1], dt);
        let token_glass = input.tokens.optical_glass(&self.palette);
        let mut glass = studio_glass(token_glass, self.environment, self.palette.primary);
        aim_studio(
            &mut glass,
            self.light.angle(),
            op.key_elevation,
            vec2(self.lean[0].value(), self.lean[1].value()),
        );
        glass.materialize = self.shown();
        self.glass = glass;
        self.clear = glass;
        self.clear.absorption = [absorption_coefficient(op.clarity, op.tint_depth); 3];
        self.clear.light = self.clear.light.map(|l| l * LENS_KEY_SHARE);
        self.underside = 1.0 - normal_reflectance(glass.ior[1]);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = geom(self.view);
        let pal = self.palette;
        let mut centers = [Vec2::ZERO; MAX_PETALS];
        let n = self.petal_centers(g, &mut centers);
        let petals = &centers[..n];
        self.draw_ring(p, g, &pal);
        self.draw_pool(p, g, &pal, petals);
        self.draw_beads(p, g, &pal);
        self.draw_g(p, g, &pal);
        self.draw_glass(p, g, petals);
        self.draw_gear(p, g, &pal);
        self.draw_readouts(p, g, &pal);
    }

    fn animating(&self) -> bool {
        self.show.running()
            || self.strip.animating()
            || self.gear.animating()
            || self.cue.animating()
            || self.petals.animating()
            || !self.open.settled(self.open_target, 0.001)
            || !self.pool.settled(self.pool_target, 0.002)
            || !self.shear[0].settled(self.shear_target[0], 0.05)
            || !self.shear[1].settled(self.shear_target[1], 0.05)
            || !self.lean[0].settled(self.lean_target[0], 0.001)
            || !self.lean[1].settled(self.lean_target[1], 0.001)
            || !self.spot[0].settled(self.spot_target[0], 0.05)
            || !self.spot[1].settled(self.spot_target[1], 0.05)
    }
}

impl VisionPetals {
    /// This frame's petal centres, with the shear of their depth (even petals near, odd far).
    fn petal_centers(&self, g: &Geom, out: &mut [Vec2; MAX_PETALS]) -> usize {
        let f = self.open.value().clamp(0.0, 1.0);
        let n = self.petals.present.clamp(1, MAX_PETALS);
        for (i, c) in out.iter_mut().enumerate().take(n) {
            let shear = self.shear[i % 2].value();
            *c = petal_center(g, i, self.petals.pitch.value(), f, self.petals.base) + vec2(shear, 0.0);
        }
        n
    }

    /// Rank 3: the limit ring round the flower and its numerals.
    fn draw_ring(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let sig = &self.sig;
        let max = sig.max_rpm;
        if max.is_nan() || max <= 0.0 {
            return;
        }
        let start = deg(g.ring_start_deg);
        let sweep = deg(g.ring_sweep_deg);
        let red = (sig.shift_rpm / max).clamp(0.0, 1.0);
        // The rpm through the opening's backlash: the engine's bounce on the limiter leaves the
        // fill still. The fill starts at idle, so nothing in it is lit at every rpm.
        let rf = (self.rev_rpm / max).clamp(0.0, 1.0);
        let idle = if sig.idle_rpm.is_finite() {
            (sig.idle_rpm / max).clamp(0.0, red)
        } else {
            0.0
        };
        let long_enough = |share: f32| g.ring_r * sweep * share >= MIN_ARC_PX;
        let static_line = static_ink(roles.ink).intensity(0.5);
        if long_enough(red) {
            p.fill(&Shape::arc(g.center, g.ring_r, 2.0, start, sweep * red, Cap::Butt), static_line);
        }
        if long_enough(1.0 - red) {
            p.fill(
                &Shape::arc(g.center, g.ring_r, g.ring_w, start + sweep * red, sweep * (1.0 - red), Cap::Butt),
                roles.warning.intensity(0.35),
            );
        }
        let cool = rf.min(red);
        if long_enough(cool - idle) {
            let head = (0.06_f32).min(cool - idle);
            p.fill(
                &Shape::arc(g.center, g.ring_r, g.ring_w, start + sweep * idle, sweep * (cool - head - idle), Cap::Round),
                pal.primary.intensity(0.5),
            );
            let (h0, h1) = (
                Vec2::polar(g.center, g.ring_r, start + sweep * (cool - head)),
                Vec2::polar(g.center, g.ring_r, start + sweep * cool),
            );
            p.fill(
                &Shape::arc(g.center, g.ring_r, g.ring_w, start + sweep * (cool - head), sweep * head, Cap::Round),
                Gradient::linear(h0, h1)
                    .stop(0.0, pal.primary.intensity(0.5))
                    .stop(1.0, pal.primary),
            );
        }
        if long_enough(rf - red) {
            p.fill(
                &Shape::arc(g.center, g.ring_r, g.ring_w, start + sweep * red, sweep * (rf - red), Cap::Butt),
                roles.warning,
            );
        }
        // A tick outside the ring and a numeral inside it every 1000 rpm.
        let label = static_ink(roles.ink);
        let numeral = TextStyle::new(self.faces.metric, g.numeral_cap)
            .paint(label)
            .align(Align::Center, VAlign::CapMiddle);
        let hot = TextStyle {
            ..numeral
        }
        .paint(roles.warning.intensity(0.8));
        for k in 0..MAX_TICKS {
            let rpm = k as f32 * 1000.0;
            if rpm > max {
                break;
            }
            let fr = rpm / max;
            let a = start + sweep * fr;
            let lit = fr <= rf;
            let over = fr > red;
            let ink = match (over, lit) {
                (true, _) => roles.warning.intensity(0.6),
                (false, true) => roles.ink.intensity(0.6),
                (false, false) => static_line,
            };
            p.fill(
                &Shape::line(Vec2::polar(g.center, g.tick_in, a), Vec2::polar(g.center, g.tick_out, a), 2.0),
                ink,
            );
            let at = Vec2::polar(g.center, g.numeral_r, a);
            p.number(at, k as i64, 1 + u8::from(k >= 10), if over { &hot } else { &numeral }, None);
        }
        let unit = TextStyle::new(self.faces.label, self.label_cap)
            .paint(label)
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(vec2(g.center.x, g.scale_label_y), "{d7}1000", &unit);
    }

    /// Rank 4, under the glass: the pool of light (the union of the petal discs, brighter at the
    /// middle), the 1000 rpm rings in it, the petals' undersides, and on the limiter the edge
    /// light under every rim.
    fn draw_pool(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, petals: &[Vec2]) {
        let level = self.pool.value().clamp(0.0, 1.0);
        let reach = 2.0 * g.petal_r + 8.0;
        let pool = Gradient::radial(g.center, reach)
            .stop(0.0, pal.secondary.intensity(level))
            .stop(0.5, pal.primary.intensity(level * (0.5 + 0.5 * POOL_EDGE)))
            .stop(1.0, pal.primary.intensity(level * POOL_EDGE));
        for c in petals {
            p.fill(&Shape::circle(*c, g.petal_r - 1.0), pool);
        }
        p.scoped(|p| {
            p.set_blend(BlendMode::Multiply);
            // The petal tips reach ring k at k x 1000 rpm: radius R (1 + opening(k x 1000)).
            let sig = &self.sig;
            for k in 1..MAX_TICKS {
                let rpm = k as f32 * 1000.0;
                if rpm >= sig.shift_rpm {
                    break;
                }
                let f = opening(rpm, sig.idle_rpm, sig.shift_rpm);
                if f <= 0.0 {
                    continue;
                }
                p.stroke(
                    &Shape::circle(g.center, g.petal_r * (1.0 + f)),
                    Color::WHITE.intensity(RING_KEEP),
                    Stroke::new(RING_PX),
                );
            }
            // Each petal's underside passes 1 − R₀ of the light under it; multiplies compound,
            // so k petals pass (1 − R₀)^k.
            for c in petals {
                p.fill(&Shape::circle(*c, g.petal_r - 1.0), Color::WHITE.intensity(self.underside));
            }
        });
        let heat = self.cue.level();
        if heat > 0.01 {
            // Not bloomed: the rims carry it, and a bloom of five rings would spill past the envelope.
            let edge = pal.shift.intensity(EDGE_LEVEL * heat);
            for c in petals {
                p.stroke(
                    &Shape::circle(*c, (g.petal_r - EDGE_INSET).max(1.0)),
                    edge,
                    Stroke::new(EDGE_PX),
                );
            }
        }
    }

    /// Rank 1: the light under each bead (`common::ShiftLights` owns the stages, the fill order
    /// and the strobe). An unlit bead is clear glass over black.
    fn draw_beads(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        p.layer(quiet_bloom(), |p| {
            for i in 0..BEADS {
                if let Some(color) = self.strip.light(i, pal) {
                    let c = g.bead_center(i);
                    p.fill(
                        &Shape::circle(c, g.bead_light_r),
                        Gradient::radial(c, g.bead_light_r)
                            .stop(0.0, color.lerp(pal.roles.ink, 0.35))
                            .stop(0.6, color)
                            .stop(1.0, color),
                    );
                }
            }
        });
    }

    /// Rank 4: the G light under its lens: where the force is felt (1.5 g reaches half the
    /// radius), a point while the tyres grip and a ring while the car slides, over a crosshair.
    fn draw_g(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let d = self.defocus.value().clamp(0.0, 1.0);
        let scale = static_ink(roles.ink).intensity(0.35);
        let arm = g.g_lens_r * 0.62;
        for v in [vec2(arm, 0.0), vec2(0.0, arm)] {
            p.fill(&Shape::line(g.g_lens - v, g.g_lens + v, 1.0), scale);
        }
        p.stroke(&Shape::circle(g.g_lens, g.g_lens_r / 6.0), scale, Stroke::rim_px(1.0));
        let c = g.g_lens + vec2(self.spot[0].value(), self.spot[1].value());
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            let point = g.g_lens_r * 0.4;
            p.fill(
                &Shape::circle(c, point),
                Gradient::radial(c, point)
                    .stop(0.0, roles.ink.intensity(0.95 * (1.0 - d)))
                    .stop(0.3, roles.ink.intensity(0.6 * (1.0 - d)))
                    .stop(0.55, pal.primary.intensity(0.4 * (1.0 - d)))
                    .stop(1.0, pal.primary.with_alpha(0.0)),
            );
            if d > 0.01 {
                let ring = g.g_lens_r * (0.1 + 0.16 * d);
                p.stroke(&Shape::circle(c, ring), roles.ink.intensity(0.7 * d), Stroke::new((ring * 0.35).max(1.0)));
            }
        });
    }

    /// All the petals, the beads and the G lens in one glass layer, then the black core over the
    /// petals' middles. Every petal is its own piece: they never share a blob group, so they
    /// never merge.
    fn draw_glass(&self, p: &mut Painter<'_>, g: &Geom, petals: &[Vec2]) {
        let glass = self.glass;
        let mut pieces = [Piece::circle(Vec2::ZERO, 1.0); MAX_PETALS];
        for (piece, c) in pieces.iter_mut().zip(petals) {
            *piece = Piece::circle(*c, g.petal_r).dome(g.petal_rise, g.petal_base);
        }
        let mut beads = [Piece::circle(Vec2::ZERO, 1.0); BEADS];
        for (i, piece) in beads.iter_mut().enumerate() {
            *piece = Piece::circle(g.bead_center(i), g.bead_r).dome(g.bead_r, 4.0);
        }
        let g_lens = [Piece::circle(g.g_lens, g.g_lens_r).dome(g.g_lens_r * 0.5, 12.0)];
        p.layer(LayerOptions::glass(0.0), |p| {
            for piece in &pieces[..petals.len()] {
                p.fill(
                    &Shape::Blob {
                        pieces: core::slice::from_ref(piece),
                        smooth: 0.0,
                    },
                    glass,
                );
            }
            for piece in &beads {
                p.fill(
                    &Shape::Blob {
                        pieces: core::slice::from_ref(piece),
                        smooth: 0.0,
                    },
                    glass,
                );
            }
            p.fill(
                &Shape::Blob {
                    pieces: &g_lens,
                    smooth: 0.0,
                },
                glass,
            );
        });
        let black = self.palette.roles.oled_black.with_alpha(CORE_ALPHA);
        p.glow(
            &Shape::circle(g.center, (g.core_r - 6.0).max(1.0)),
            black,
            Glow {
                sigma: 3.0,
                intensity: 1.0,
                fill_inside: true,
            },
        );
    }

    /// Rank 1: the gear on its core, under a clear dome of its own.
    fn draw_gear(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let cap = if self.gear.gear().label().len() > 1 {
            g.gear_cap_two
        } else {
            g.gear_cap
        };
        self.gear.draw(p, g.center, self.faces.gear, cap, pal);
        let heat = self.cue.level();
        if heat > 0.01 {
            p.layer(quiet_bloom(), |p| {
                let c = self.gear.color(pal).fade(0.35 * heat);
                self.gear.draw_with(p, g.center, self.faces.gear, cap, c);
            });
        }
        let lens = [Piece::circle(g.center, g.lens_r).dome(g.lens_rise, g.lens_base)];
        let clear = self.clear;
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(
                &Shape::Blob {
                    pieces: &lens,
                    smooth: 0.0,
                },
                clear,
            );
        });
    }

    /// Rank 2 and below, in the open: the speed, its unit, the rpm readout, the G label and the
    /// logo zone.
    fn draw_readouts(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let label_ink = static_ink(roles.ink);
        let digits = TextStyle::new(self.faces.speed, g.speed_cap)
            .paint(roles.ink)
            .align(Align::Right, VAlign::CapMiddle)
            .tabular();
        p.number(vec2(g.speed_right, g.speed_y), self.speed.value(), 3, &digits, None);
        let unit = TextStyle::new(self.faces.label, self.label_cap)
            .paint(label_ink)
            .tracking(self.tracking)
            .align(Align::Right, VAlign::CapMiddle);
        p.text(vec2(g.speed_right, g.unit_y), self.sig.unit.label(), &unit);
        // The rpm readout to the nearest 100, its label after it.
        let rpm_label = TextStyle::new(self.faces.label, self.label_cap)
            .paint(label_ink)
            .tracking(self.tracking)
            .align(Align::Right, VAlign::CapMiddle);
        let label_w = p.measure("RPM", &rpm_label).width;
        p.text(vec2(g.speed_right, g.rpm_y), "RPM", &rpm_label);
        let rpm_style = TextStyle::new(self.faces.metric, g.rpm_cap)
            .paint(roles.ink.intensity(DATA_LEVEL))
            .align(Align::Right, VAlign::CapMiddle)
            .tabular();
        // To the nearest 100 the last two figures are always 0: a static part, drawn in the static
        // ink, so only the figures that change are bright.
        let zeros_style = TextStyle { ..rpm_style }.paint(label_ink);
        let zeros = p.text(vec2(g.speed_right - label_w - 12.0, g.rpm_y), "00", &zeros_style);
        let hundreds = self.rpm_shown / 100;
        if hundreds > 0 {
            p.number(vec2(zeros.min.x, g.rpm_y), hundreds, 3, &rpm_style, None);
        }
        let g_label = TextStyle::new(self.faces.label, self.label_cap)
            .paint(label_ink)
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(vec2(g.g_lens.x, g.g_label_y), "G", &g_label);
        let style = LogoStyle {
            tint: label_ink,
            text: label_ink.into(),
            cap: self.label_cap,
            ..LogoStyle::new(self.faces.wide)
        };
        logo::draw(p, g.logo_zone(), &self.logo, &style);
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(VisionPetals::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::optics::{view_through, Dispersion, Profile};

    const R: f32 = COCKPIT.petal_r;

    fn centers(n: usize, f: f32) -> Vec<Vec2> {
        (0..n)
            .map(|i| petal_center(&COCKPIT, i, 360.0 / n as f32, f, -90.0))
            .collect()
    }

    /// Petals covering point `q` for `n` petals at opening `f`.
    fn depth(q: Vec2, n: usize, f: f32) -> u32 {
        centers(n, f).iter().filter(|c| (q - **c).length() < R).count() as u32
    }

    #[test]
    fn at_the_shift_point_every_petal_passes_through_the_middle() {
        for n in 1..=MAX_PETALS {
            for c in centers(n, 1.0) {
                assert!(((c - COCKPIT.center).length() - R).abs() < 1e-3, "n {n}: {c:?}");
            }
        }
    }

    #[test]
    fn the_first_petal_points_up_and_the_bounding_radius_is_d_plus_r() {
        let c0 = centers(6, 0.5)[0];
        // The turn: half a pitch (30°) anticlockwise from straight up.
        let a = (c0 - COCKPIT.center).y.atan2((c0 - COCKPIT.center).x).to_degrees();
        assert!((a - (-120.0)).abs() < 1e-3, "{a}");
        for (f, want) in [(0.0, R), (0.5, 1.5 * R), (1.0, 2.0 * R)] {
            let reach = centers(6, f)
                .iter()
                .map(|c| (*c - COCKPIT.center).length() + R)
                .fold(0.0_f32, f32::max);
            assert!((reach - want).abs() < 1e-3, "f {f}: {reach}");
        }
    }

    #[test]
    fn the_rosette_is_unchanged_by_a_turn_of_one_pitch() {
        let n = 7;
        let f = 80.0 / R;
        let pitch = 360.0 / n as f32;
        let set = centers(n, f);
        for c in &set {
            let rel = *c - COCKPIT.center;
            let turned = COCKPIT.center + Vec2::polar(Vec2::ZERO, rel.length(), rel.y.atan2(rel.x) - deg(pitch));
            assert!(set.iter().any(|o| (*o - turned).length() < 1e-2), "{turned:?}");
        }
    }

    #[test]
    fn neighbouring_centres_at_the_shift_point_are_2r_sin_pi_over_n() {
        for (n, want) in [(2, 2.0), (3, 1.7321), (4, 1.4142), (6, 1.0), (10, 0.6180)] {
            let c = centers(n, 1.0);
            let gap = (c[1] - c[0]).length() / R;
            assert!((gap - want).abs() < 1e-3, "n {n}: {gap}");
        }
    }

    #[test]
    fn two_petals_at_the_shift_point_overlap_nowhere() {
        for x in (-230..=230).step_by(3) {
            for y in (-240..=220).step_by(3) {
                let q = vec2(x as f32, y as f32);
                assert!(depth(q, 2, 1.0) <= 1, "{q:?}");
            }
        }
    }

    #[test]
    fn the_opening_is_zero_below_idle_and_never_a_nan() {
        assert_eq!(opening(500.0, 800.0, 7000.0), 0.0);
        assert_eq!(opening(9000.0, 800.0, 7000.0), 1.0);
        assert_eq!(opening(3000.0, 800.0, 800.0), 0.0);
        assert_eq!(opening(3000.0, 800.0, 0.0), 0.0);
        assert_eq!(opening(f32::NAN, 800.0, 7000.0), 0.0);
        assert!((opening(3900.0, 800.0, 7000.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn neutral_is_the_closed_disc_and_reverse_points_down() {
        assert_eq!(petals_of(Gear::Neutral), (1, -90.0));
        assert_eq!(petals_of(Gear::Reverse), (1, 90.0));
        assert_eq!(petals_of(Gear::Forward(10)), (10, -90.0));
        let sig = Signals {
            gear: Gear::Neutral,
            idle_rpm: 800.0,
            shift_rpm: 7000.0,
            ..Signals::default()
        };
        assert_eq!(VisionPetals::open_target_of(&sig, 6000.0), 0.0);
        let down = petal_center(&COCKPIT, 0, 360.0, 1.0, 90.0);
        assert!(down.y > COCKPIT.center.y + R - 1e-3, "{down:?}");
    }

    #[test]
    fn a_new_petal_starts_on_petal_zero_and_a_folding_one_ends_there() {
        let t = Tokens::default();
        let mut petals = Petals::new(&t);
        petals.snap(Gear::Forward(3));
        petals.update(Gear::Forward(4), 0.0);
        assert_eq!(petals.present, 4);
        let pitch = petals.pitch.value();
        let p0 = petal_center(&COCKPIT, 0, pitch, 0.7, petals.base);
        let p3 = petal_center(&COCKPIT, 3, pitch, 0.7, petals.base);
        assert!((p0 - p3).length() < 1e-3, "{p0:?} {p3:?}");
        for _ in 0..120 {
            petals.update(Gear::Forward(4), 1.0 / 60.0);
        }
        assert!((petals.pitch.value() - 90.0).abs() < 0.05);
        // Down: the fourth petal stays until it reaches petal 0, then goes.
        petals.update(Gear::Forward(3), 1.0 / 60.0);
        assert_eq!(petals.present, 4);
        for _ in 0..120 {
            petals.update(Gear::Forward(3), 1.0 / 60.0);
        }
        assert_eq!(petals.present, 3);
        assert!(!petals.animating());
    }

    #[test]
    fn the_stack_follows_stokes_free_two_face_glass() {
        let r0 = normal_reflectance(Dispersion::SAPPHIRE.primaries()[1]);
        assert!((r0 - 0.0770).abs() < 5e-4, "{r0}");
        let sigma = absorption_coefficient(0.96, 80.0);
        // The light under a petal crosses its dome at the middle: rise plus base.
        let path = COCKPIT.petal_rise + COCKPIT.petal_base;
        let top = (1.0 - r0) * (-sigma * path).exp();
        let t2 = (1.0 - r0) * top;
        // One petal is exactly both faces.
        assert!((stack_transmission(1, r0, top) - t2).abs() < 1e-6);
        // The undersides alone: two petals pass the square of one.
        assert!(((1.0 - r0).powi(2) - (1.0 - r0) * (1.0 - r0)).abs() < 1e-7);
        // The drawn stack of two is within 0.8 points of T2², of three within 2.1.
        assert!((stack_transmission(2, r0, top) - t2 * t2).abs() < 0.008);
        assert!((stack_transmission(3, r0, top) - t2.powi(3)).abs() < 0.021);
        for (k, want) in [(1, 0.836), (2, 0.692), (3, 0.565), (4, 0.453)] {
            assert!((stack_transmission(k, r0, top) - want).abs() < 0.002, "k {k}");
        }
        // Every extra petal passes less light: the depths read.
        for k in 1..10 {
            assert!(stack_transmission(k + 1, r0, top) < stack_transmission(k, r0, top) - 0.04);
        }
    }

    #[test]
    fn everything_stays_inside_the_cockpit_envelope() {
        let t = Tokens::default();
        let env = t.layout.cockpit_envelope;
        let g = &COCKPIT;
        let inside = |r: Rect, what: &str| {
            assert!(env.contains(r.min) && env.contains(r.max), "{what} {r:?} in {env:?}");
        };
        let reach = 2.0 * g.petal_r + SHEAR_PX_PER_G[1] * G_LIMIT;
        inside(Rect::from_center_size(g.center, Vec2::splat(2.0 * reach)), "open flower");
        for i in 0..BEADS {
            inside(Rect::from_center_size(g.bead_center(i), Vec2::splat(2.0 * g.bead_r)), "bead");
        }
        inside(Rect::from_center_size(g.g_lens, Vec2::splat(2.0 * g.g_lens_r)), "G lens");
        inside(g.logo_zone(), "logo zone");
        // The ring's ticks and its numerals.
        for k in 0..=9 {
            let a = deg(g.ring_start_deg + g.ring_sweep_deg * k as f32 / 9.0);
            let tick = Vec2::polar(g.center, g.tick_out, a);
            assert!(env.contains(tick), "tick {tick:?}");
            let at = Vec2::polar(g.center, g.numeral_r, a);
            inside(Rect::from_center_size(at, Vec2::splat(g.numeral_cap * 1.6)), "numeral");
        }
        // Speed: three digits of cap 96 left of its right edge.
        inside(
            Rect::from_xywh(g.speed_right - 3.0 * 0.6 * g.speed_cap / 0.7, g.speed_y - 48.0, 3.0 * 0.6 * g.speed_cap / 0.7, 96.0),
            "speed",
        );
    }

    #[test]
    fn the_beads_clear_the_ring_and_the_open_flower_clears_the_ring() {
        let g = &COCKPIT;
        let ring_top = g.center.y - g.tick_out;
        assert!(g.bead_y + g.bead_r < ring_top, "beads overlap the ticks");
        assert!(2.0 * g.petal_r + SHEAR_PX_PER_G[1] * G_LIMIT < g.ring_r - g.ring_w, "flower reaches the ring");
        // The numerals sit between the open flower and the ring (a figure reaches 0.8 of its cap
        // from its centre, corner to corner).
        let open = 2.0 * g.petal_r + SHEAR_PX_PER_G[1] * G_LIMIT;
        assert!(g.numeral_r - 0.8 * g.numeral_cap > open, "numerals under the open flower");
        assert!(g.numeral_r + 0.8 * g.numeral_cap < g.ring_r - g.ring_w * 0.5, "numerals on the ring");
        // The speed and the G lens clear the ring's ticks.
        assert!(g.speed_right - 3.0 * 0.6 * g.speed_cap / 0.7 > g.center.x + g.tick_out);
        assert!(g.g_lens.x + g.g_lens_r < g.center.x - g.tick_out);
    }

    #[test]
    fn the_gear_sits_where_its_lens_tilts_less_than_22_degrees() {
        let g = &COCKPIT;
        let dome = Profile {
            thickness: g.lens_rise,
            bevel: g.lens_r,
            base: g.lens_base,
            exponent: 2.0,
        };
        let clear = (0..g.lens_r as i32)
            .rev()
            .map(|r| r as f32)
            .find(|r| dome.normal(g.lens_r - r, vec2(1.0, 0.0)).z >= deg(22.0).cos())
            .unwrap_or(0.0);
        let eta = Dispersion::SAPPHIRE.primaries()[1];
        let sight = view_through(&dome, g.lens_r - clear, vec2(1.0, 0.0), eta);
        let seen = clear + sight.offset.x;
        // The gear glyph's half height, and half the width of "10" at its smaller cap (two figures
        // of about 0.47 em each, the cap being 0.7 em: 0.67 of the cap).
        assert!(g.gear_cap * 0.5 < seen, "gear half cap {} beyond {seen}", g.gear_cap * 0.5);
        assert!(g.gear_cap_two * 0.68 < seen, "two-character gear beyond {seen}");
        // The black core covers everything the lens shows of the middle.
        assert!(g.core_r > seen);
    }

    #[test]
    fn the_static_ink_never_brightens() {
        let pal = Palette::family(&Tokens::default(), "liquidGlass");
        let s = static_ink(pal.roles.ink);
        assert!(s.luminance() <= STATIC_LUMA + 1e-3);
        let dim = pal.roles.ink.intensity(0.05);
        assert_eq!(static_ink(dim), dim);
    }
}
