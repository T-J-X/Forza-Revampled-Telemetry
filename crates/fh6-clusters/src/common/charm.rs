//! The charm pendant: a small object on a cord that hangs from a hook on a dash's top edge and
//! swings with the car (TJX, 2026-12-09: "each dash can have a charm pendant in 3d or 2d if its
//! fitting can be enabled via osd"). Spec: `docs/specs/charm.md`, which points at Lead · Design's
//! `CHARM-SPEC.md` (rules CH1 to CH10), `FIT-LIST.md` and the board's R0 pass.
//!
//! One shared feature, off by default everywhere:
//!
//! - [`FIT_LIST`]: the 74 dashes of the fit list, keyed by catalog display name: 29 may offer a
//!   charm (its render style, 2D or 3D, and the charms it offers), 45 never do.
//! - [`CharmLane`]: the four corner lanes (cockpit left and right, hood left and right) and the
//!   notch between two pods, which a dash that has one brings itself, and
//!   [`declaration`]: the lane each dash declares for the cockpit and the hood. Every dash
//!   declares none today; a dash adds its lane (with its glance zones) only once its next board
//!   shows the charm passing CH2 in that lane. The OSD rows show only for a dash that is a fit
//!   "yes" *and* declares a lane for the edited view ([`offered`]).
//! - [`Pendulum`]: the swing (spec section 4), driven by the packet's lateral and longitudinal G,
//!   with the presets of [`CharmSwing`]. Fixed size, no allocation.
//! - [`Pendant`]: what a host runs next to the active cluster: it decides whether the charm shows
//!   (fit, lane, the driver's `Charm` choice), runs the pendulum and draws the cord and the charm
//!   in the cluster's local space, right after the cluster's own draw, so it rides the cluster's
//!   layout (height, scale, pixel orbit), its fade and the OLED idle dim (CH7).
//! - [`swept_hull`] and [`check_lanes`]: the CH2 check `dash_gates` runs on every dash (gate
//!   "charm lane").
//!
//! 3D charms load a sprite atlas ([`SpriteAtlas`]) when one is present and fall back to their 2D
//! charm when it is missing (the hybrid rule). No sprites exist yet and none has passed
//! Tools · Asset check, so [`SPRITES_APPROVED`] is false: every charm draws 2D.
use fh6_core::config::{AppConfig, CharmId, CharmSwing};
use fh6_core::theme::ClusterTheme;
use fh6_kit::color::Oklch;
use fh6_kit::math::finite_or;
use fh6_kit::{
    vec2, Align, Color, FontId, FrameInput, ImageId, ImagePaint, Logo, Painter, Radii, Rect, Setup, Shadow, Shape,
    Spring, SpringSpec, Stroke, TextStyle, VAlign, Vec2, View,
};

// ----- the sign of the cabin's G (97% rule) ---------------------------------------------------

/// The sign that turns the packet's `acceleration_x` (as `FH6TelemetryData::lateral_g`) into
/// the cabin's lateral G, positive toward the driver's right.
///
/// Not verified against the real game (spec section 4, the board's R0 pass): a long right-hand
/// corner must swing the charm to the left of the screen (outward). Until a real lap checks it,
/// this constant is the one place the sign lives; flip it to `-1.0` if the lap shows the charm
/// swinging inward. The kit's `Signals::g_lat` documents positive as "acceleration to the
/// right", which is what `1.0` assumes.
pub const ACCEL_X_CABIN_SIGN: f32 = 1.0;

/// The sign that turns the packet's `acceleration_z` (as `FH6TelemetryData::longitudinal_g`)
/// into the cabin's longitudinal G, positive when accelerating (the kit's `Signals::g_long`).
/// Under braking the charm swings forward, away from the camera.
pub const ACCEL_Z_CABIN_SIGN: f32 = 1.0;

// ----- the swing (spec section 4) --------------------------------------------------------------

/// The pendulum's natural frequency (Hz): a 0.2 m cord, `omega = 2 pi x 1.1`.
pub const SWING_HZ: f32 = 1.1;
/// The widest clamp (degrees): the Full preset's, and the one the CH2 hull is taken at.
pub const CLAMP_FULL_DEG: f32 = 28.0;
/// The clamp (degrees) of a [`CharmLane::CentreNotch`] whose full swing would touch a glance zone.
pub const CLAMP_NARROW_DEG: f32 = 18.0;
/// How far a 2D charm rocks about its own ring (degrees, either way).
pub const ROCK_MAX_DEG: f32 = 6.0;
/// How much smaller a charm reads swung fully forward (braking, at [`CLAMP_FULL_DEG`]).
pub const FORE_SHRINK: f32 = 0.06;
/// How much larger it reads swung fully back toward the camera (accelerating).
pub const AFT_GROW: f32 = 0.04;

/// The damping ratio and clamp of a swing preset.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwingParams {
    /// Damping ratio.
    pub zeta: f32,
    /// Clamp either way (radians).
    pub clamp: f32,
}

/// The damping and clamp of `swing`; `None` for [`CharmSwing::Still`], which parks the charm at
/// its rest pose.
#[must_use]
pub fn swing_params(swing: CharmSwing) -> Option<SwingParams> {
    match swing {
        CharmSwing::Full => Some(SwingParams {
            zeta: 0.18,
            clamp: CLAMP_FULL_DEG.to_radians(),
        }),
        CharmSwing::Calm => Some(SwingParams {
            zeta: 0.30,
            clamp: 18.0_f32.to_radians(),
        }),
        CharmSwing::Still => None,
    }
}

/// The pitch row of a 3D charm's sprite (spec section 3: rows at −20°, 0° and +20°).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PitchRow {
    /// −20°: swung back toward the camera (accelerating).
    Toward,
    /// 0°: hanging straight.
    Level,
    /// +20°: swung forward, away from the camera (braking).
    Away,
}

impl PitchRow {
    /// The row's index in the sprite atlas (0 = −20°, 1 = 0°, 2 = +20°).
    #[must_use]
    pub const fn index(self) -> u32 {
        match self {
            PitchRow::Toward => 0,
            PitchRow::Level => 1,
            PitchRow::Away => 2,
        }
    }
}

/// One damped pendulum per charm (spec section 4): the swing in the screen plane and, with the
/// same spring and its own state, the fore/aft swing toward and away from the camera.
///
/// The spec's equation, `theta'' = omega^2 (theta* - theta) - 2 zeta omega theta'`, is the kit's
/// [`Spring`] exactly: `Spring` solves that linear damped oscillator in closed form over each
/// frame's `dt`, with the target held for the frame, so it is used as it is (period `1 / 1.1` s,
/// the preset's damping). The clamp is applied after each step and zeroes the velocity
/// ([`Spring::reset`]), so the charm never bounces off it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pendulum {
    swing: Spring,
    fore: Spring,
    rock: f32,
    /// The lane's own clamp (radians): the preset's holds where it is narrower.
    limit: f32,
}

impl Default for Pendulum {
    fn default() -> Self {
        Self::new()
    }
}

impl Pendulum {
    /// A pendulum at rest, hanging straight down.
    #[must_use]
    pub fn new() -> Self {
        let spec = SpringSpec::new(1.0 / SWING_HZ, 0.30);
        Self {
            swing: Spring::new(spec, 0.0),
            fore: Spring::new(spec, 0.0),
            rock: 0.0,
            limit: CLAMP_FULL_DEG.to_radians(),
        }
    }

    /// Keeps the swing within `degrees` either way, whatever the preset allows
    /// ([`CharmLane::clamp_deg`]).
    pub fn hold_within(&mut self, degrees: f32) {
        self.limit = degrees.to_radians();
    }

    /// Back to rest (θ = 0, still): after the dash was hidden, paused or stale, and in
    /// [`CharmSwing::Still`].
    pub fn rest(&mut self) {
        self.swing.reset(0.0);
        self.fore.reset(0.0);
        self.rock = 0.0;
    }

    /// Advances `dt` seconds with the packet's `lateral_g` and `longitudinal_g` (in g, as
    /// `FH6TelemetryData` gives them) under `swing`.
    pub fn update(&mut self, lateral_g: f32, longitudinal_g: f32, swing: CharmSwing, dt: f32) {
        let Some(params) = swing_params(swing) else {
            self.rest();
            return;
        };
        let clamp = params.clamp.min(self.limit);
        let a_lat = finite_or(lateral_g, 0.0) * ACCEL_X_CABIN_SIGN;
        let a_long = finite_or(longitudinal_g, 0.0) * ACCEL_Z_CABIN_SIGN;
        // theta* = atan(-a_lat / 1 g): accelerating to the right swings it to the left.
        let step = |spring: &mut Spring, target: f32| {
            spring.spec.zeta = params.zeta;
            let v = spring.update(target.clamp(-clamp, clamp), dt);
            if v.abs() > clamp {
                spring.reset(v.clamp(-clamp, clamp));
            }
        };
        step(&mut self.swing, (-a_lat).atan());
        // Braking (a_long < 0) swings it forward, away from the camera (phi > 0).
        step(&mut self.fore, (-a_long).atan());
        // A 2D charm does not spin: it rocks about its ring, trailing the cord's motion, up to
        // ROCK_MAX_DEG at the swing speed of a full-clamp swing through the bottom.
        let omega = std::f32::consts::TAU * SWING_HZ;
        let full_speed = omega * CLAMP_FULL_DEG.to_radians();
        let rel = (self.swing.velocity() / full_speed).clamp(-1.0, 1.0);
        self.rock = -ROCK_MAX_DEG.to_radians() * finite_or(rel, 0.0);
    }

    /// The swing angle θ in the screen plane (radians; 0 hangs straight down, positive swings
    /// to the right of the screen).
    #[must_use]
    pub fn angle(&self) -> f32 {
        self.swing.value()
    }

    /// θ' (radians per second).
    #[must_use]
    pub fn angular_velocity(&self) -> f32 {
        self.swing.velocity()
    }

    /// The fore/aft angle φ (radians; positive swings forward, away from the camera).
    #[must_use]
    pub fn fore(&self) -> f32 {
        self.fore.value()
    }

    /// How far a 2D charm's body is rocked about its ring (radians, within ±[`ROCK_MAX_DEG`]).
    #[must_use]
    pub fn rock(&self) -> f32 {
        self.rock
    }

    /// How large the charm reads: down to `1 - FORE_SHRINK` swung fully forward, up to
    /// `1 + AFT_GROW` swung fully back, in proportion to φ over [`CLAMP_FULL_DEG`].
    #[must_use]
    pub fn scale(&self) -> f32 {
        let k = (self.fore() / CLAMP_FULL_DEG.to_radians()).clamp(-1.0, 1.0);
        if k >= 0.0 {
            1.0 - FORE_SHRINK * k
        } else {
            1.0 - AFT_GROW * k
        }
    }

    /// The sprite's pitch row: past half the full clamp forward or back, the ±20° row.
    #[must_use]
    pub fn pitch_row(&self) -> PitchRow {
        let half = CLAMP_FULL_DEG.to_radians() * 0.5;
        let f = self.fore();
        if f >= half {
            PitchRow::Away
        } else if f <= -half {
            PitchRow::Toward
        } else {
            PitchRow::Level
        }
    }

    /// True while it still moves.
    #[must_use]
    pub fn moving(&self) -> bool {
        self.swing.velocity().abs() > 1e-3 || self.fore.velocity().abs() > 1e-3
    }
}

// ----- lanes (spec section 2) -----------------------------------------------------------------

/// The cockpit anchor the spec's 4K lane coordinates are given at (`CockpitAnchorX/Y` default).
const COCKPIT_ANCHOR: Vec2 = vec2(1920.0, 1835.0);
/// The hood anchor the spec's 4K lane coordinates are given at (`BonnetAnchorX/Y` default).
const HOOD_ANCHOR: Vec2 = vec2(1920.0, 1760.0);

/// A corner lane a dash keeps free for the charm (spec section 2). Coordinates are in the
/// cluster's local units (4K px around the view's anchor), so the lane moves with the dash's
/// height, scale and the pixel orbit; the hook stays on the dash's top edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CharmLane {
    /// Cockpit, outboard left (the default): hook (1370, 1515) at 4K, lane 340 x 420.
    CockpitLeft,
    /// Cockpit right: hook (2470, 1515), lane 340 x 420.
    CockpitRight,
    /// Hood left (2D dashes only): hook (1160, 1540), lane 240 x 300.
    HoodLeft,
    /// Hood right (2D dashes only): hook (2680, 1540), lane 240 x 300.
    HoodRight,
    /// Cockpit: the notch between two pods, for a dash whose form has one (Lead · Design,
    /// 2026-12-15; Twin Dial Charm first). The dash brings the measures, in 4K px.
    CentreNotch {
        /// The hook (x, y) with the view's default anchor.
        hook: (i16, i16),
        /// The lane box (width, height), its top edge centred on the hook.
        size: (i16, i16),
        /// The cord's length.
        cord: i16,
        /// The tallest charm (CH6: 64 to 110).
        charm_max: i16,
        /// The full swing would touch a glance zone, so the charm keeps to
        /// [`CLAMP_NARROW_DEG`].
        narrow: bool,
    },
}

impl CharmLane {
    /// The four corner lanes, which any dash can take.
    pub const CORNERS: [CharmLane; 4] = [
        CharmLane::CockpitLeft,
        CharmLane::CockpitRight,
        CharmLane::HoodLeft,
        CharmLane::HoodRight,
    ];

    /// The view the lane belongs to.
    #[must_use]
    pub const fn view(self) -> View {
        match self {
            CharmLane::CockpitLeft | CharmLane::CockpitRight | CharmLane::CentreNotch { .. } => View::Cockpit,
            CharmLane::HoodLeft | CharmLane::HoodRight => View::Hood,
        }
    }

    fn anchor(self) -> Vec2 {
        match self.view() {
            View::Hood => HOOD_ANCHOR,
            View::Cockpit | View::Chase => COCKPIT_ANCHOR,
        }
    }

    /// The hook at 4K with the view's default anchor (spec section 2).
    #[must_use]
    pub fn hook_4k(self) -> Vec2 {
        match self {
            CharmLane::CockpitLeft => vec2(1370.0, 1515.0),
            CharmLane::CockpitRight => vec2(2470.0, 1515.0),
            CharmLane::HoodLeft => vec2(1160.0, 1540.0),
            CharmLane::HoodRight => vec2(2680.0, 1540.0),
            CharmLane::CentreNotch { hook: (x, y), .. } => vec2(f32::from(x), f32::from(y)),
        }
    }

    /// The lane box at 4K with the view's default anchor (spec section 2).
    #[must_use]
    pub fn box_4k(self) -> Rect {
        match self {
            CharmLane::CockpitLeft => Rect::from_xywh(1200.0, 1515.0, 340.0, 420.0),
            CharmLane::CockpitRight => Rect::from_xywh(2300.0, 1515.0, 340.0, 420.0),
            CharmLane::HoodLeft => Rect::from_xywh(1040.0, 1540.0, 240.0, 300.0),
            CharmLane::HoodRight => Rect::from_xywh(2560.0, 1540.0, 240.0, 300.0),
            CharmLane::CentreNotch {
                hook: (x, y),
                size: (w, h),
                ..
            } => {
                let (x, y, w, h) = (f32::from(x), f32::from(y), f32::from(w), f32::from(h));
                Rect::from_xywh(x - 0.5 * w, y, w, h)
            }
        }
    }

    /// The hook in local units.
    #[must_use]
    pub fn hook(self) -> Vec2 {
        self.hook_4k() - self.anchor()
    }

    /// The lane box in local units.
    #[must_use]
    pub fn lane_box(self) -> Rect {
        self.box_4k().translate(-self.anchor())
    }

    /// The cord's length (local px): 150 in the cockpit's corners, 90 in the hood's, a notch's own.
    #[must_use]
    pub fn cord(self) -> f32 {
        match self {
            CharmLane::CockpitLeft | CharmLane::CockpitRight => 150.0,
            CharmLane::HoodLeft | CharmLane::HoodRight => 90.0,
            CharmLane::CentreNotch { cord, .. } => f32::from(cord),
        }
    }

    /// The charm body's height (local px): 110 in the cockpit's corners, 80 in the hood's, a
    /// notch's own (CH6: 64 to 110).
    #[must_use]
    pub fn charm_height(self) -> f32 {
        match self {
            CharmLane::CockpitLeft | CharmLane::CockpitRight => 110.0,
            CharmLane::HoodLeft | CharmLane::HoodRight => 80.0,
            CharmLane::CentreNotch { charm_max, .. } => f32::from(charm_max),
        }
    }

    /// How far the charm may swing here, either way (degrees).
    #[must_use]
    pub const fn clamp_deg(self) -> f32 {
        match self {
            CharmLane::CentreNotch { narrow: true, .. } => CLAMP_NARROW_DEG,
            _ => CLAMP_FULL_DEG,
        }
    }
}

/// A glance zone a dash declares for the charm lane gate (CH2): gear, speed, the shift strip or
/// rev device, the limiter cue or warning lamps, as a box in local units (x, y, w, h).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlanceZone {
    /// What it holds (`"gear"`, `"speed"`, `"shift"`).
    pub name: &'static str,
    /// The box in local units: x, y, width, height.
    pub xywh: [f32; 4],
}

impl GlanceZone {
    /// The box as a rectangle.
    #[must_use]
    pub fn rect(&self) -> Rect {
        let [x, y, w, h] = self.xywh;
        Rect::from_xywh(x, y, w, h)
    }
}

/// What a dash declares for the charm: its lane per view (`charm_lane`), whether the lane hangs
/// over the dash's hardware (the charm then casts its 4 px shadow), and the glance zones the
/// lane gate checks the swept hull against.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CharmDecl {
    /// The cockpit lane, if any.
    pub cockpit: Option<CharmLane>,
    /// The hood lane, if any (2D dashes only).
    pub hood: Option<CharmLane>,
    /// The lanes hang over the dash's hardware, which takes the charm's soft shadow; over OLED
    /// black there is none.
    pub over_hardware: bool,
    /// The dash's glance zones in its cockpit layout.
    pub cockpit_glance: &'static [GlanceZone],
    /// The dash's glance zones in its hood layout.
    pub hood_glance: &'static [GlanceZone],
}

impl CharmDecl {
    /// No lane in either view: the charm never shows and the OSD rows stay hidden.
    pub const NONE: CharmDecl = CharmDecl {
        cockpit: None,
        hood: None,
        over_hardware: false,
        cockpit_glance: &[],
        hood_glance: &[],
    };

    /// The lane for `view` (none in the chase cameras).
    #[must_use]
    pub const fn lane(&self, view: View) -> Option<CharmLane> {
        match view {
            View::Cockpit => self.cockpit,
            View::Hood => self.hood,
            View::Chase => None,
        }
    }

    /// The glance zones for `view`.
    #[must_use]
    pub const fn glance(&self, view: View) -> &'static [GlanceZone] {
        match view {
            View::Cockpit => self.cockpit_glance,
            View::Hood => self.hood_glance,
            View::Chase => &[],
        }
    }
}

/// The charm declaration of `theme`: its `charm_lane` for the cockpit and the hood.
///
/// Every dash declares [`CharmDecl::NONE`] today. A fit-list "yes" dash adds one match arm here
/// only when its next board shows the charm on, at rest and at the clamp, in its lane, and that
/// board passes R0 with Lead · Design (spec section 7). The arm names the lane per view and the
/// glance zones (gear, speed, shift strip or rev device, limiter cue, warning lamps) the
/// `dash_gates` lane gate checks the swept hull against.
#[must_use]
pub const fn declaration(theme: ClusterTheme) -> CharmDecl {
    let _ = theme;
    CharmDecl::NONE
}

// ----- the fit list ---------------------------------------------------------------------------

/// How a dash draws its charm (CH10): a rendered sprite or a flat kit drawing. A dash never mixes
/// the two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharmRender {
    /// 2D: kit-drawn and flat (VFD, neon, dot-matrix, psychedelic and abstract dashes).
    Flat2d,
    /// 3D: a rendered sprite under the dash's studio (rendered-hardware dashes). Falls back to
    /// its 2D charm while no approved sprite is loaded, and shows no charm in the hood view.
    Sprite3d,
}

/// What a fit-list "yes" dash offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CharmFit {
    /// Its render style.
    pub render: CharmRender,
    /// The charms the OSD picker shows, in the fit list's order (the first is the default).
    pub charms: &'static [CharmId],
}

/// One row of the fit list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FitRow {
    /// The dash's catalog display name.
    pub display: &'static str,
    /// `Some` for a "yes".
    pub fit: Option<CharmFit>,
}

const fn yes(display: &'static str, render: CharmRender, charms: &'static [CharmId]) -> FitRow {
    FitRow {
        display,
        fit: Some(CharmFit { render, charms }),
    }
}

const fn no(display: &'static str) -> FitRow {
    FitRow { display, fit: None }
}

use CharmId::TsurikawaRing as C2;
use CharmId::{BrandFob as C5, Omamori as C1, PrismShard as C6, SapphireDrop as C3, TitaniumPiston as C4};
use CharmRender::{Flat2d as D2, Sprite3d as D3};

/// Rows in the fit list.
pub const FIT_ROWS: usize = 74;

/// Lead · Design's fit list (`FIT-LIST.md`, 2026-12-09, and Twin Dial Charm's row of
/// 2026-12-15): 29 yes, 45 no, in its order.
pub static FIT_LIST: [FitRow; FIT_ROWS] = [
    // Supercar: 2 yes.
    yes("AMG MBUX Classic", D3, &[C5, C4]),
    yes("AMG MBUX Superscreen", D3, &[C5, C3]),
    no("AMG MBUX Supersport"),
    no("AMG MBUX Track Pace"),
    no("McLaren Slim Display"),
    no("Revuelto Corsa"),
    no("GT3 RS Apogee"),
    no("LFA V10 Nürburgring"),
    // Hypercar: 4 yes.
    yes("Pagani Horologerie", D3, &[C4, C5]),
    yes("Bugatti Tourbillon", D3, &[C5, C4]),
    yes("Koenigsegg Gyro", D3, &[C4, C5]),
    yes("Rattrapante Sector", D3, &[C4, C3]),
    no("T.50 Floodlit"),
    no("AMG ONE F1"),
    no("Valkyrie LMP1"),
    no("Bionic Spaceframe"),
    // Motorsport: 1 yes.
    yes("Drift Glass", D3, &[C2, C1]),
    no("GT7 Cockpit Pro"),
    no("Bonnet Line"),
    no("Rack Focus"),
    no("Sim Input Trace"),
    no("Sim Pit Wall"),
    no("Bosch DDU"),
    no("GT7 Modular Tripod"),
    // Retro: 7 yes.
    yes("Hakosuka S20", D3, &[C1, C2]),
    yes("Skyline R34 MFD", D3, &[C1, C2]),
    yes("GT-R Nismo MFD", D3, &[C1, C4]),
    yes("Z Nismo Sport", D3, &[C1, C2]),
    yes("Glyph Dot Matrix", D2, &[C2, C6]),
    yes("Synthwave Outrun", D2, &[C6, C2]),
    no("Retro Cyber"),
    no("Porsche Analog"),
    yes("Twin Dial Charm", D3, &[C5, C4]),
    // Liquid Glass: 4 yes.
    yes("Liquid Glass", D3, &[C3]),
    yes("Sapphire Mystery", D3, &[C3, C4]),
    yes("Dichroic Louvre", D3, &[C3, C6]),
    yes("Shibuya Chromatic Prisma", D2, &[C6, C2]),
    no("Vernier Loupe"),
    no("Aperture Nine"),
    no("Lumen Etch"),
    no("Fibre-Optic Corona"),
    // Apple Vision: 3 yes.
    yes("CarPlay Island", D3, &[C5, C3]),
    yes("Vision Spatial Glass", D3, &[C3]),
    yes("Star Sail Origami", D2, &[C6, C2]),
    no("Windshield HUD"),
    no("AR Nav Wayfinder"),
    no("Geodesic Well"),
    no("Lightpainter"),
    no("Tread Seismograph"),
    // Psychedelic: 4 yes.
    yes("Kinetic Liquid Metal", D3, &[C3, C6]),
    yes("Aurora Veil", D2, &[C6]),
    yes("Chrono Multiverse", D2, &[C6, C2]),
    yes("Abyssal Shear Bloom", D2, &[C6]),
    no("Harmonograph Drive"),
    no("Cymatic Resonance Field"),
    no("Isochromatic Load Path"),
    no("Aero Smoke Tunnel"),
    // Sci-Fi: 1 yes.
    yes("EVA Bio-Sync", D2, &[C1, C6]),
    no("F-35 Helmet HMD"),
    no("Tesla ADAS"),
    no("Aero Plasma Blade"),
    no("Arc Ladder Cascade"),
    no("Chrono Event Horizon"),
    no("Neural Cyber Synapse"),
    no("Solaris Warp Core"),
    // Abstract: 3 yes.
    yes("Liquid Morph", D2, &[C6, C3]),
    yes("Vision Petals", D2, &[C6]),
    yes("Suminagashi Marble", D2, &[C6]),
    no("Faraday Mandala"),
    no("Golden Angle"),
    no("Hopf Fibration"),
    no("Hyperbolic Tiles"),
    no("Kaleidoscope Mirror"),
    no("Lorenz Butterfly"),
];

/// The fit list's row for `theme`, by its catalog display name; `None` for a dash the list does
/// not cover (none today).
#[must_use]
pub fn fit_row(theme: ClusterTheme) -> Option<&'static FitRow> {
    let display = crate::catalog::entry(theme)?.display;
    FIT_LIST.iter().find(|r| r.display == display)
}

/// What `theme` offers when it is a fit-list "yes"; `None` for a "no" or a dash not on the list.
#[must_use]
pub fn fit(theme: ClusterTheme) -> Option<&'static CharmFit> {
    fit_row(theme)?.fit.as_ref()
}

/// The lane `theme` hangs its charm in for `view` under `decl`, with what it offers: the dash is
/// a fit "yes", `decl` names a lane for `view`, and a 3D dash is not in the hood view (a real
/// charm there would hang behind the camera). The OSD shows the charm rows only then.
#[must_use]
pub fn offered(theme: ClusterTheme, view: View, decl: &CharmDecl) -> Option<(CharmLane, &'static CharmFit)> {
    let fit = fit(theme)?;
    let lane = decl.lane(view).filter(|l| l.view() == view)?;
    if view == View::Hood && fit.render == CharmRender::Sprite3d {
        return None;
    }
    Some((lane, fit))
}

/// The charm `theme` hangs under `cfg`: the driver's `CharmStyle` when the dash offers it, else
/// the first charm it offers.
#[must_use]
pub fn chosen(cfg: &AppConfig, theme: ClusterTheme, fit: &CharmFit) -> Option<CharmId> {
    cfg.charm_style(theme)
        .filter(|c| fit.charms.contains(c))
        .or_else(|| fit.charms.first().copied())
}

/// The charm `charms` holds `steps` along from `current`, wrapping (the OSD's Charm style row).
#[must_use]
pub fn step_charm(charms: &[CharmId], current: CharmId, steps: i32) -> Option<CharmId> {
    let n = charms.len() as i32;
    if n == 0 {
        return None;
    }
    let at = charms.iter().position(|c| *c == current).unwrap_or(0) as i32;
    charms.get((at + steps).rem_euclid(n) as usize).copied()
}

// ----- the lane gate (CH2) ------------------------------------------------------------------

/// The margin the swept hull keeps from every glance zone (CH2, local px).
pub const HULL_MARGIN: f32 = 24.0;

/// A charm's body size at `height` (local px): width by height. The ring or eyelet it hangs by
/// is the top of the body.
#[must_use]
pub fn body_size(charm: CharmId, height: f32) -> Vec2 {
    let w = match charm {
        CharmId::Omamori => 0.62,
        CharmId::TsurikawaRing => 0.66,
        CharmId::SapphireDrop => 0.62,
        CharmId::TitaniumPiston => 0.58,
        CharmId::BrandFob => 0.50,
        CharmId::PrismShard => 0.44,
    };
    vec2(height * w, height)
}

/// The swept hull of a charm of `size` hung in `lane` (local units): the box that holds the cord
/// and the body at every angle up to the lane's clamp ([`CharmLane::clamp_deg`]) either way, with the
/// body rocked up to ±[`ROCK_MAX_DEG`] and read up to `1 + AFT_GROW` larger. CH2 adds
/// [`HULL_MARGIN`] to it.
#[must_use]
pub fn swept_hull(lane: CharmLane, size: Vec2) -> Rect {
    let hook = lane.hook();
    let cord = lane.cord();
    let s = 1.0 + AFT_GROW;
    let (hw, h) = (size.x * 0.5 * s, size.y * s);
    let corners = [vec2(-hw, 0.0), vec2(hw, 0.0), vec2(-hw, h), vec2(hw, h)];
    let clamp = lane.clamp_deg().to_radians();
    let rock = ROCK_MAX_DEG.to_radians();
    let mut hull = Rect::from_points(hook, hook);
    // Half-degree steps: a corner's extreme between two samples is off by under 0.01 px here.
    let steps = (lane.clamp_deg() * 4.0) as i32;
    for i in -steps..=steps {
        let theta = clamp * i as f32 / steps as f32;
        let ring = hook + vec2(theta.sin(), theta.cos()) * cord;
        hull = hull.union(&Rect::from_points(ring, ring));
        for r in [-rock, 0.0, rock] {
            let body = theta + r;
            let (sn, cs) = body.sin_cos();
            for c in corners {
                // The body's local "down" is the cord's direction at angle `body`.
                let p = ring + vec2(c.x * cs + c.y * sn, -c.x * sn + c.y * cs);
                hull = hull.union(&Rect::from_points(p, p));
            }
        }
    }
    hull.expand(1.0)
}

/// Why a dash's charm declaration fails the lane gate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LaneError {
    /// It declares a lane but is not a fit-list "yes".
    NotFit {
        /// The view.
        view: View,
    },
    /// The lane named for a view belongs to the other view.
    WrongView {
        /// The view.
        view: View,
        /// The lane.
        lane: CharmLane,
    },
    /// A 3D dash declares a hood lane (a 3D charm never shows in the hood view).
    SpriteInHood {
        /// The lane.
        lane: CharmLane,
    },
    /// It declares a lane but no glance zones for the view, so CH2 cannot be shown to hold.
    NoGlanceZones {
        /// The view.
        view: View,
    },
    /// The swept hull plus [`HULL_MARGIN`] touches a glance zone.
    Overlap {
        /// The view.
        view: View,
        /// The lane.
        lane: CharmLane,
        /// The zone it touches.
        zone: &'static str,
        /// The hull with its margin (local units).
        hull: Rect,
    },
}

fn touches(a: &Rect, b: &Rect) -> bool {
    !(a.max.x < b.min.x || b.max.x < a.min.x || a.max.y < b.min.y || b.max.y < a.min.y)
}

/// The CH2 lane gate for `theme` declaring `decl`: for each view with a lane, the dash is a fit
/// "yes", the lane is that view's, a 3D dash has no hood lane, the view names its glance zones,
/// and the swept hull of the largest charm the dash offers, at the clamp both ways plus
/// [`HULL_MARGIN`], touches none of them. A declaration without lanes passes.
///
/// # Errors
/// The first [`LaneError`] found.
pub fn check_lanes(theme: ClusterTheme, decl: &CharmDecl) -> Result<(), LaneError> {
    for view in [View::Cockpit, View::Hood] {
        let Some(lane) = decl.lane(view) else { continue };
        let Some(fit) = fit(theme) else {
            return Err(LaneError::NotFit { view });
        };
        if lane.view() != view {
            return Err(LaneError::WrongView { view, lane });
        }
        if view == View::Hood && fit.render == CharmRender::Sprite3d {
            return Err(LaneError::SpriteInHood { lane });
        }
        let zones = decl.glance(view);
        if zones.is_empty() {
            return Err(LaneError::NoGlanceZones { view });
        }
        for charm in fit.charms {
            let hull = swept_hull(lane, body_size(*charm, lane.charm_height())).expand(HULL_MARGIN);
            if let Some(z) = zones.iter().find(|z| touches(&hull, &z.rect())) {
                return Err(LaneError::Overlap {
                    view,
                    lane,
                    zone: z.name,
                    hull,
                });
            }
        }
    }
    Ok(())
}

// ----- colours (CH3, section 5) -------------------------------------------------------------

/// The four inks of a charm: its cord, its body, the body's shade and its detail. Neutral, blue,
/// violet and brown tones only: never red, amber or a shift colour, never lit (CH3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CharmInk {
    /// The cord, strap or chain.
    pub cord: Color,
    /// The body's main tint.
    pub body: Color,
    /// The body's second tint (shade side, band, facet).
    pub shade: Color,
    /// Detail lines, rings, the glyph.
    pub detail: Color,
}

/// The sRGB hex of a charm's inks: cord, body, shade, detail. Each stays under 7:1 on OLED black
/// (section 5; so also under 60% of a white gear numeral's luminance, CH3) and above the
/// near-black floor ([`NEAR_BLACK_FLOOR`]).
#[must_use]
pub const fn ink_hex(charm: CharmId) -> [u32; 4] {
    match charm {
        // Indigo silk pouch, slate-indigo braided cord, a silver knot glyph.
        CharmId::Omamori => [0x6A76B0, 0x2A3A86, 0x1E2A66, 0x8A909C],
        // A woven slate strap and a clear acrylic ring.
        CharmId::TsurikawaRing => [0x5C6478, 0x8A909C, 0x3E4456, 0x6E7482],
        // Two flat sapphire tints on a fine titanium cable.
        CharmId::SapphireDrop => [0x7A808C, 0x3F6FD0, 0x24479E, 0x6F8CC8],
        // A dark machined body with engraved titanium lines on a satin ball chain.
        CharmId::TitaniumPiston => [0x7A808C, 0x1E2330, 0x151923, 0x8A909C],
        // Brown leather with a lighter stitch, a steel split ring.
        CharmId::BrandFob => [0x8A909C, 0x4E4038, 0x3A2F29, 0x7A6A5E],
        // A pale prism with cyan and violet fringes on a thin chain.
        CharmId::PrismShard => [0x7A808C, 0x7C8396, 0x3F95A8, 0x7F68C8],
    }
}

/// The steel of the brand fob's roundel.
const ROUNDEL_HEX: u32 = 0x6E7482;

/// The darkest a charm's ink may be (linear luminance): over OLED black its dark side keeps its
/// silhouette.
pub const NEAR_BLACK_FLOOR: f32 = 0.008;

/// The hue distance (OKLCH degrees) within which a charm tint counts as the dash's shift colour.
const SHIFT_HUE_GUARD: f32 = 30.0;
/// Below this OKLCH chroma a colour has no hue to clash with.
const CHROMA_NEUTRAL: f32 = 0.04;

/// `c`, or a neutral grey of the same lightness when its hue is within [`SHIFT_HUE_GUARD`] of the
/// dash's shift colour `shift` (CH3: never the shift-light colour).
#[must_use]
pub fn guard_shift(c: Color, shift: Oklch) -> Color {
    let o = c.to_oklch();
    if shift.c < CHROMA_NEUTRAL || o.c < CHROMA_NEUTRAL || Oklch::hue_distance(o.h, shift.h) > SHIFT_HUE_GUARD {
        return c;
    }
    let (r, g, b) = Oklch::new(o.l, 0.0, o.h).to_linear_rgb_clipped();
    Color::linear(r, g, b, c.a)
}

/// The inks of `charm` for a dash whose shift light is `shift`.
#[must_use]
pub fn ink(charm: CharmId, shift: Color) -> CharmInk {
    let s = shift.to_oklch();
    let [cord, body, shade, detail] = ink_hex(charm).map(|h| guard_shift(Color::rgb_u32(h), s));
    CharmInk {
        cord,
        body,
        shade,
        detail,
    }
}

// ----- 3D sprites -------------------------------------------------------------------------------

/// Set once Tools · Blender's sprites pass Tools · Asset check at 1:1 and Lead · Design has seen
/// them on a refreshed board (the R0 pass). Until then no sprite is loaded and every 3D charm
/// draws its 2D charm.
pub const SPRITES_APPROVED: bool = false;
/// Yaw frames per pitch row (10° steps).
pub const SPRITE_YAW_FRAMES: u32 = 36;
/// Pitch rows (−20°, 0°, +20°).
pub const SPRITE_PITCH_ROWS: u32 = 3;
/// A frame's size at 4K use (px).
pub const SPRITE_FRAME_PX: u32 = 256;
/// Frames per atlas row: the 108 frames are laid out 12 across and 9 down (3072 x 2304 px), so
/// the atlas stays inside every GPU's 8192 px texture limit (36 across would be 9216 px). Pitch
/// row `p` takes atlas rows `3p` to `3p + 2`; yaw frame `y` sits at column `y % 12`, row
/// `3p + y / 12`.
pub const SPRITE_COLUMNS: u32 = 12;
/// The atlas's size in px.
pub const SPRITE_ATLAS_PX: (u32, u32) = (
    SPRITE_COLUMNS * SPRITE_FRAME_PX,
    (SPRITE_YAW_FRAMES * SPRITE_PITCH_ROWS).div_ceil(SPRITE_COLUMNS) * SPRITE_FRAME_PX,
);

/// The folder name of `charm`'s assets under `assets/charms/`.
#[must_use]
pub const fn asset_dir(charm: CharmId) -> &'static str {
    match charm {
        CharmId::Omamori => "omamori",
        CharmId::TsurikawaRing => "tsurikawa_ring",
        CharmId::SapphireDrop => "sapphire_drop",
        CharmId::TitaniumPiston => "titanium_piston",
        CharmId::BrandFob => "brand_fob",
        CharmId::PrismShard => "prism_shard",
    }
}

/// A charm's loaded sprite atlas (straight-alpha PNG; the kit premultiplies it on upload).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpriteAtlas {
    /// The atlas image.
    pub image: ImageId,
}

impl SpriteAtlas {
    /// The UV rectangle of the frame at `yaw` (radians; 0 faces front) in `row`.
    #[must_use]
    pub fn frame_uv(yaw: f32, row: PitchRow) -> Rect {
        let step = std::f32::consts::TAU / SPRITE_YAW_FRAMES as f32;
        let y = (finite_or(yaw, 0.0) / step)
            .round()
            .rem_euclid(SPRITE_YAW_FRAMES as f32) as u32;
        let frame = row.index() * SPRITE_YAW_FRAMES + y;
        let (col, line) = (frame % SPRITE_COLUMNS, frame / SPRITE_COLUMNS);
        let (w, h) = (SPRITE_ATLAS_PX.0 as f32, SPRITE_ATLAS_PX.1 as f32);
        let px = SPRITE_FRAME_PX as f32;
        Rect::from_xywh(col as f32 * px / w, line as f32 * px / h, px / w, px / h)
    }
}

/// Loads `charm`'s sprite atlas, `assets/charms/<charm>/sprites.png`, when the assets folder holds
/// it and it has the atlas's size; `None` otherwise, and the charm draws 2D (the hybrid rule).
#[must_use]
pub fn load_atlas(setup: &mut Setup<'_>, charm: CharmId) -> Option<SpriteAtlas> {
    let path = setup.assets?.join("charms").join(asset_dir(charm)).join("sprites.png");
    if !path.is_file() {
        tracing::debug!(path = %path.display(), "no charm sprite: the charm draws 2D");
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) if setup.images.source_size(image) == Some(SPRITE_ATLAS_PX) => Some(SpriteAtlas { image }),
        Ok(image) => {
            tracing::warn!(
                path = %path.display(),
                size = ?setup.images.source_size(image),
                expected = ?SPRITE_ATLAS_PX,
                "charm sprite atlas has the wrong size: the charm draws 2D"
            );
            None
        }
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "charm sprite atlas did not load: the charm draws 2D");
            None
        }
    }
}

// ----- the pendant a host runs ---------------------------------------------------------------

/// What hangs this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Hang {
    lane: CharmLane,
    charm: CharmId,
    /// The approved sprite to draw, if any (else the 2D charm).
    sprite: Option<SpriteAtlas>,
    ink: CharmInk,
    over_hardware: bool,
}

/// The charm pendant of one cluster: the host owns one next to its active cluster, calls
/// [`Pendant::update`] after the cluster's `update` and [`Pendant::draw`] right after the
/// cluster's `draw` (same painter, same layout), and [`Pendant::rest`] on every frame the dash is
/// hidden (paused, stale, not in front), so it shows again at rest. With the charm off, or no
/// lane, `draw` records nothing: the frame is the cluster's alone.
#[derive(Debug, Clone)]
pub struct Pendant {
    theme: ClusterTheme,
    decl: CharmDecl,
    pendulum: Pendulum,
    hang: Option<Hang>,
    sprites: [Option<SpriteAtlas>; 6],
    logo_image: Option<ImageId>,
    name_font: Option<FontId>,
}

impl Pendant {
    /// The pendant of `theme`, with the dash's own [`declaration`].
    #[must_use]
    pub fn new(theme: ClusterTheme) -> Self {
        Self {
            theme,
            decl: declaration(theme),
            pendulum: Pendulum::new(),
            hang: None,
            sprites: [None; 6],
            logo_image: None,
            name_font: None,
        }
    }

    /// The same pendant with `decl` in place of the dash's declaration: for previews and tests
    /// only (`preview-export`'s charm review states), never for the overlay.
    #[must_use]
    pub fn with_declaration(mut self, decl: CharmDecl) -> Self {
        self.decl = decl;
        self
    }

    /// The declaration in use.
    #[must_use]
    pub fn declaration(&self) -> &CharmDecl {
        &self.decl
    }

    /// Loads the sprite atlas of every 3D charm the dash offers, once sprites are approved
    /// ([`SPRITES_APPROVED`]); until then it loads nothing.
    pub fn load_sprites(&mut self, setup: &mut Setup<'_>) {
        if !SPRITES_APPROVED {
            return;
        }
        let Some(fit) = fit(self.theme).filter(|f| f.render == CharmRender::Sprite3d) else {
            return;
        };
        for charm in fit.charms {
            if let Some(slot) = self.sprites.get_mut(charm_index(*charm)) {
                *slot = load_atlas(setup, *charm);
            }
        }
    }

    /// Back to rest: call it on every frame the dash is hidden, paused or stale.
    pub fn rest(&mut self) {
        self.pendulum.rest();
    }

    /// The pendulum.
    #[must_use]
    pub fn pendulum(&self) -> &Pendulum {
        &self.pendulum
    }

    /// True when the charm draws this frame.
    #[must_use]
    pub fn shown(&self) -> bool {
        self.hang.is_some()
    }

    /// True while the charm still swings (the host keeps rendering).
    #[must_use]
    pub fn animating(&self) -> bool {
        self.hang.is_some() && self.pendulum.moving()
    }

    /// Advances with this frame: whether the charm hangs (fit, lane, the driver's `Charm`), its
    /// inks against the palette's shift colour, and the pendulum from the packet's G under
    /// `CharmSwing`.
    pub fn update(&mut self, input: &FrameInput<'_>) {
        let cfg = input.config;
        // The driver's choice first: off (the default) skips the fit-list lookup.
        let hang = cfg
            .charm(self.theme)
            .then(|| offered(self.theme, input.view, &self.decl))
            .flatten()
            .and_then(|(lane, fit)| {
                let charm = chosen(cfg, self.theme, fit)?;
                let sprite = if fit.render == CharmRender::Sprite3d {
                    self.sprites.get(charm_index(charm)).copied().flatten()
                } else {
                    None
                };
                Some(Hang {
                    lane,
                    charm,
                    sprite,
                    ink: ink(charm, input.palette.shift),
                    over_hardware: self.decl.over_hardware,
                })
            });
        match hang {
            Some(h) => {
                if self.hang.is_none_or(|old| old.lane != h.lane) {
                    // Shown again (or in a new lane): it appears at rest.
                    self.pendulum.rest();
                }
                self.pendulum.hold_within(h.lane.clamp_deg());
                self.pendulum.update(
                    input.telemetry.lateral_g(),
                    input.telemetry.longitudinal_g(),
                    cfg.charm_swing(),
                    input.dt,
                );
            }
            None => self.pendulum.rest(),
        }
        self.hang = hang;
        self.logo_image = input.logo.image.filter(|_| !input.logo.loading);
        self.name_font = Some(input.fonts.wide);
    }

    /// Draws the cord and the charm in the cluster's local space (the painter as the cluster's
    /// `draw` left it). `logo` is the frame's logo (the brand fob shows its image, or the custom
    /// name). Records nothing while the charm does not hang.
    pub fn draw(&self, p: &mut Painter<'_>, logo: &Logo) {
        let Some(h) = self.hang else { return };
        let lane = h.lane;
        let theta = self.pendulum.angle();
        let hook = lane.hook();
        let ring = hook + vec2(theta.sin(), theta.cos()) * lane.cord();
        let height = lane.charm_height();
        let size = body_size(h.charm, height);
        // The cord: a straight 1 px anti-aliased segment from the hook to the charm's ring.
        p.fill(&Shape::line(hook, ring, p.device_px()), h.ink.cord);
        p.save();
        p.translate(ring);
        // Positive θ swings right; the kit's rotation turns "down" to the left for a positive
        // angle, so the body turns by −(θ + rock).
        p.rotate_about(-(theta + self.pendulum.rock()), Vec2::ZERO);
        p.scale(self.pendulum.scale());
        if h.over_hardware {
            // A 4 px soft shadow onto the hardware below (never onto OLED black).
            let silhouette = Rect::from_xywh(-size.x * 0.5, 0.0, size.x, size.y);
            p.shadow(
                &Shape::round_rect(silhouette, size.x * 0.3),
                Shadow::new(vec2(0.0, 4.0), 2.0, Color::BLACK.with_alpha(0.55)),
            );
        }
        match h.sprite {
            Some(atlas) => {
                let uv = SpriteAtlas::frame_uv(0.0, self.pendulum.pitch_row());
                let side = size.x.max(size.y);
                let rect = Rect::from_xywh(-side * 0.5, 0.0, side, side);
                let mut paint = ImagePaint::new(atlas.image, rect);
                paint.uv = uv;
                p.fill(&Shape::rect(rect), paint);
            }
            None => {
                let fob = Fob {
                    image: self.logo_image,
                    name: logo.custom_name.trim(),
                    font: self.name_font,
                };
                draw_flat(p, h.charm, height, &h.ink, &fob);
            }
        }
        p.restore();
    }
}

fn charm_index(charm: CharmId) -> usize {
    CharmId::ALL.iter().position(|c| *c == charm).unwrap_or(0)
}

// ----- the six 2D charms ----------------------------------------------------------------------

/// What the brand fob's roundel shows: the driven car's brand dial (the host's loaded logo, no
/// second decode), else the custom name engraved, else plain steel.
#[derive(Debug, Clone, Copy, Default)]
pub struct Fob<'a> {
    /// The brand dial already loaded for the logo zone.
    pub image: Option<ImageId>,
    /// The driver's custom name.
    pub name: &'a str,
    /// The font the name is engraved in.
    pub font: Option<FontId>,
}

/// Draws `charm` flat at body `height`, hanging from its ring at the origin with +y down (the
/// OSD's charm picker draws its cells with this too). `fob` feeds the brand fob's roundel.
pub fn draw_flat(p: &mut Painter<'_>, charm: CharmId, height: f32, ink: &CharmInk, fob: &Fob<'_>) {
    let h = height;
    let hair = p.device_px();
    match charm {
        CharmId::Omamori => {
            // A knot loop, then the pouch: two-tone, with a small square emblem and a knot glyph.
            p.stroke(
                &Shape::circle(vec2(0.0, 0.07 * h), 0.06 * h),
                ink.cord,
                Stroke::new(0.03 * h),
            );
            let pouch = Rect::from_xywh(-0.31 * h, 0.16 * h, 0.62 * h, 0.84 * h);
            p.fill(
                &Shape::round_rect(pouch, Radii::new(0.10 * h, 0.10 * h, 0.06 * h, 0.06 * h)),
                ink.body,
            );
            let band = Rect::from_xywh(pouch.min.x, 0.16 * h, pouch.width(), 0.16 * h);
            p.fill(
                &Shape::round_rect(band, Radii::new(0.10 * h, 0.10 * h, 0.0, 0.0)),
                ink.shade,
            );
            let emblem = Rect::from_center_size(vec2(0.0, 0.62 * h), vec2(0.30 * h, 0.30 * h));
            p.stroke(&Shape::rect(emblem), ink.detail, Stroke::new(0.022 * h));
            p.fill(&Shape::circle(emblem.center(), 0.05 * h), ink.detail);
            p.fill(
                &Shape::line(vec2(-0.09 * h, 0.24 * h), vec2(0.09 * h, 0.24 * h), 0.025 * h),
                ink.detail,
            );
        }
        CharmId::TsurikawaRing => {
            // A woven strap down to a clear ring.
            let r = 0.30 * h;
            let strap = Rect::from_xywh(-0.08 * h, 0.0, 0.16 * h, h - 2.0 * r + 0.06 * h);
            p.fill(&Shape::round_rect(strap, 0.03 * h), ink.shade);
            p.fill(
                &Shape::line(vec2(0.0, 0.02 * h), vec2(0.0, strap.max.y - 0.02 * h), hair),
                ink.cord,
            );
            let centre = vec2(0.0, h - r);
            p.fill(&Shape::ring(centre, r - 0.045 * h, 0.09 * h), ink.body);
            p.stroke(&Shape::circle(centre, r - 0.09 * h), ink.detail, Stroke::new(hair));
        }
        CharmId::SapphireDrop => {
            // An eyelet, then a faceted drop in two flat tints with its facet lines.
            p.stroke(
                &Shape::circle(vec2(0.0, 0.05 * h), 0.045 * h),
                ink.cord,
                Stroke::new(0.02 * h),
            );
            let top = vec2(0.0, 0.12 * h);
            let bottom = vec2(0.0, h);
            let left = [top, vec2(-0.31 * h, 0.66 * h), vec2(-0.22 * h, 0.90 * h), bottom];
            let right = [top, vec2(0.31 * h, 0.66 * h), vec2(0.22 * h, 0.90 * h), bottom];
            p.fill(&Shape::Polygon { points: &left }, ink.body);
            p.fill(&Shape::Polygon { points: &right }, ink.shade);
            let girdle = [vec2(-0.31 * h, 0.66 * h), vec2(0.0, 0.74 * h), vec2(0.31 * h, 0.66 * h)];
            p.fill(
                &Shape::Polyline {
                    points: &girdle,
                    width: hair * 1.5,
                    closed: false,
                },
                ink.detail,
            );
        }
        CharmId::TitaniumPiston => {
            // A ball-chain eyelet, then the piston as an engraved line drawing: crown, three ring
            // grooves, the pin and the skirt.
            p.stroke(
                &Shape::circle(vec2(0.0, 0.05 * h), 0.045 * h),
                ink.cord,
                Stroke::new(0.02 * h),
            );
            let body = Rect::from_xywh(-0.29 * h, 0.12 * h, 0.58 * h, 0.88 * h);
            p.fill(&Shape::round_rect(body, 0.05 * h), ink.body);
            p.stroke(&Shape::round_rect(body, 0.05 * h), ink.detail, Stroke::new(0.02 * h));
            for i in 0..3 {
                let y = 0.24 * h + i as f32 * 0.07 * h;
                p.fill(
                    &Shape::line(vec2(body.min.x, y), vec2(body.max.x, y), 0.014 * h),
                    ink.detail,
                );
            }
            p.stroke(
                &Shape::circle(vec2(0.0, 0.68 * h), 0.07 * h),
                ink.detail,
                Stroke::new(0.018 * h),
            );
            p.fill(
                &Shape::rect(Rect::from_xywh(body.min.x, 0.86 * h, body.width(), 0.14 * h)),
                ink.shade,
            );
        }
        CharmId::BrandFob => draw_fob(p, h, ink, fob),
        CharmId::PrismShard => {
            // A long hexagonal crystal with offset cyan and violet fringes.
            p.stroke(
                &Shape::circle(vec2(0.0, 0.05 * h), 0.04 * h),
                ink.cord,
                Stroke::new(0.018 * h),
            );
            let w = 0.22 * h;
            let shard = [
                vec2(0.0, 0.10 * h),
                vec2(w, 0.30 * h),
                vec2(w, 0.80 * h),
                vec2(0.0, h),
                vec2(-w, 0.80 * h),
                vec2(-w, 0.30 * h),
            ];
            let fringe = 0.025 * h;
            for (dx, paint) in [(-fringe, ink.shade), (fringe, ink.detail)] {
                let moved = shard.map(|v| v + vec2(dx, 0.0));
                p.fill(
                    &Shape::Polyline {
                        points: &moved,
                        width: hair * 2.0,
                        closed: true,
                    },
                    paint,
                );
            }
            p.fill(&Shape::Polygon { points: &shard }, ink.body);
        }
    }
}

/// The brand fob: a steel split ring, a stitched leather tab and the roundel with the driven
/// car's brand dial (the host's loaded logo, no second decode), else the custom name engraved,
/// else plain steel.
fn draw_fob(p: &mut Painter<'_>, h: f32, ink: &CharmInk, fob: &Fob<'_>) {
    p.stroke(
        &Shape::circle(vec2(0.0, 0.10 * h), 0.09 * h),
        ink.cord,
        Stroke::new(0.025 * h),
    );
    let tab = Rect::from_xywh(-0.25 * h, 0.19 * h, 0.50 * h, 0.81 * h);
    p.fill(&Shape::round_rect(tab, 0.12 * h), ink.body);
    p.stroke(
        &Shape::round_rect(tab.inset(0.04 * h), 0.09 * h),
        ink.detail,
        Stroke::new(p.device_px()),
    );
    let centre = vec2(0.0, 0.58 * h);
    let r = 0.17 * h;
    let steel = Color::rgb_u32(ROUNDEL_HEX);
    p.fill(&Shape::circle(centre, r), steel);
    p.fill(&Shape::circle(centre, r * 0.86), ink.shade);
    if let Some(image) = fob.image {
        let side = 2.0 * r * 0.72;
        let (iw, ih) = p.images().source_size(image).unwrap_or((1, 1));
        let aspect = iw.max(1) as f32 / ih.max(1) as f32;
        let size = if aspect >= 1.0 {
            vec2(side, side / aspect)
        } else {
            vec2(side * aspect, side)
        };
        let rect = Rect::from_center_size(centre, size);
        p.fill(
            &Shape::rect(rect),
            ImagePaint::new(image, rect).tint(Color::WHITE.fade(0.8)),
        );
        return;
    }
    let name = fob.name.trim();
    let Some(font) = fob.font.filter(|_| !name.is_empty()) else {
        return;
    };
    // Engraved: steel on the dark roundel, at least the nano size (12 px). A name too long for
    // the roundel at that size shows its first letter as a monogram.
    const NANO: f32 = 12.0;
    let style = |cap: f32| {
        TextStyle::new(font, cap)
            .paint(steel)
            .align(Align::Center, VAlign::CapMiddle)
    };
    let room = 2.0 * r * 0.80;
    let at_nano = p.measure(name, &style(NANO)).width.max(1e-3);
    let cap = (NANO * room / at_nano).min(0.24 * h);
    if cap >= NANO {
        p.text(centre, name, &style(cap));
    } else {
        let first = name.char_indices().nth(1).map_or(name, |(i, _)| &name[..i]);
        p.text(centre, first, &style((0.22 * h).max(NANO)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{Category, CATALOG};
    use std::collections::BTreeSet;

    #[test]
    fn the_fit_list_has_29_yes_and_45_no_and_covers_the_catalog() {
        assert_eq!(FIT_LIST.len(), CATALOG.len());
        let yes = FIT_LIST.iter().filter(|r| r.fit.is_some()).count();
        assert_eq!((yes, FIT_LIST.len() - yes), (29, 45));
        let names: BTreeSet<&str> = FIT_LIST.iter().map(|r| r.display).collect();
        assert_eq!(names.len(), FIT_LIST.len(), "no dash is listed twice");
        for row in &FIT_LIST {
            let n = CATALOG.iter().filter(|e| e.display == row.display).count();
            assert_eq!(n, 1, "{:?} names exactly one catalog dash", row.display);
            if let Some(f) = row.fit {
                assert!((1..=2).contains(&f.charms.len()), "{}: one or two charms", row.display);
            }
        }
        assert!(CATALOG.iter().all(|e| names.contains(e.display)));
        assert_eq!(
            fit(ClusterTheme::TwinDialCharm).map(|f| (f.render, f.charms)),
            Some((CharmRender::Sprite3d, &[CharmId::BrandFob, CharmId::TitaniumPiston][..]))
        );
    }

    /// Twin Dial Charm's lane as Lead · Design ruled it on 2026-12-15 (`FIT-LIST.md`).
    const NOTCH: CharmLane = CharmLane::CentreNotch {
        hook: (1920, 1527),
        size: (308, 282),
        cord: 130,
        charm_max: 110,
        narrow: false,
    };

    #[test]
    fn a_centre_notch_hangs_the_charm_on_the_dash_s_own_measures() {
        assert_eq!((NOTCH.view(), NOTCH.hook()), (View::Cockpit, vec2(0.0, -308.0)));
        assert_eq!((NOTCH.cord(), NOTCH.charm_height()), (130.0, 110.0));
        let (hook, b) = (NOTCH.hook(), NOTCH.lane_box());
        assert_eq!((b.width(), b.height()), (308.0, 282.0));
        assert_eq!((b.center().x, b.min.y), (hook.x, hook.y));
        // The full swing of both of its charms stays inside the lane.
        for c in fit(ClusterTheme::TwinDialCharm).expect("a yes").charms {
            let hull = swept_hull(NOTCH, body_size(*c, NOTCH.charm_height()));
            assert!(hull.min.x >= b.min.x && hull.max.x <= b.max.x, "{c:?}: {hull:?}");
            assert!(hull.max.y <= b.max.y, "{c:?}: {hull:?}");
        }
        // A dash whose full swing would touch a glance zone keeps to 18 degrees in every preset.
        let CharmLane::CentreNotch {
            hook,
            size,
            cord,
            charm_max,
            ..
        } = NOTCH
        else {
            unreachable!("a notch");
        };
        let tight = CharmLane::CentreNotch {
            hook,
            size,
            cord,
            charm_max,
            narrow: true,
        };
        let body = body_size(CharmId::BrandFob, 110.0);
        assert!(swept_hull(tight, body).width() < 0.8 * swept_hull(NOTCH, body).width());
        for (lane, widest) in [(NOTCH, 28.0f32), (tight, 18.0)] {
            let mut p = Pendulum::new();
            p.hold_within(lane.clamp_deg());
            for _ in 0..600 {
                p.update(-3.0, 0.0, CharmSwing::Full, 1.0 / 120.0);
            }
            assert!((p.angle().to_degrees() - widest).abs() < 0.01, "{lane:?}");
        }
    }

    #[test]
    fn the_fit_list_counts_match_per_category() {
        let expected = [
            (Category::Supercar, 2),
            (Category::Hypercar, 4),
            (Category::Motorsport, 1),
            (Category::Retro, 7),
            (Category::LiquidGlass, 4),
            (Category::AppleVision, 3),
            (Category::Psychedelic, 4),
            (Category::SciFi, 1),
            (Category::Abstract, 3),
        ];
        for (cat, n) in expected {
            let got = CATALOG
                .iter()
                .filter(|e| e.category == cat && fit(e.theme).is_some())
                .count();
            assert_eq!(got, n, "{cat:?}");
        }
        assert_eq!(
            fit(ClusterTheme::LiquidGlass).map(|f| (f.render, f.charms)),
            Some((CharmRender::Sprite3d, &[CharmId::SapphireDrop][..]))
        );
        assert_eq!(
            fit(ClusterTheme::DriftGlass).map(|f| f.charms),
            Some(&[CharmId::TsurikawaRing, CharmId::Omamori][..])
        );
        assert_eq!(fit(ClusterTheme::Gt7HoodPro), None, "Bonnet Line is a no");
        assert_eq!(
            fit(ClusterTheme::AuroraVeil).map(|f| f.render),
            Some(CharmRender::Flat2d)
        );
    }

    #[test]
    fn every_dash_declares_no_lane_today_so_no_dash_offers_a_charm() {
        for e in &CATALOG {
            assert_eq!(declaration(e.theme), CharmDecl::NONE, "{}", e.display);
            for view in [View::Cockpit, View::Hood, View::Chase] {
                assert!(offered(e.theme, view, &declaration(e.theme)).is_none());
            }
            assert_eq!(check_lanes(e.theme, &declaration(e.theme)), Ok(()));
        }
    }

    #[test]
    fn lanes_sit_where_the_spec_puts_them() {
        assert_eq!(CharmLane::CockpitLeft.hook(), vec2(-550.0, -320.0));
        assert_eq!(CharmLane::CockpitRight.hook(), vec2(550.0, -320.0));
        assert_eq!(CharmLane::HoodLeft.hook(), vec2(-760.0, -220.0));
        assert_eq!(CharmLane::HoodRight.hook(), vec2(760.0, -220.0));
        // Cockpit envelope x -720..720, y -320..240; hood -880..880, -220..180 (tokens).
        let cockpit = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
        let hood = Rect::from_xywh(-880.0, -220.0, 1760.0, 400.0);
        for lane in CharmLane::CORNERS {
            let b = lane.lane_box();
            let env = if lane.view() == View::Hood { hood } else { cockpit };
            assert!(
                env.contains(b.min) && env.contains(b.max),
                "{lane:?} inside its envelope"
            );
            assert_eq!(
                (b.center().x, b.min.y),
                (lane.hook().x, lane.hook().y),
                "{lane:?}: the hook on the middle of the top edge"
            );
            // CH6: cord 90..160, body 64..110, under 25% of the lane.
            assert!((90.0..=160.0).contains(&lane.cord()));
            assert!((64.0..=110.0).contains(&lane.charm_height()));
            for c in CharmId::ALL {
                let s = body_size(c, lane.charm_height());
                assert!(s.x * s.y < 0.25 * b.width() * b.height(), "{lane:?} {c:?}");
            }
        }
    }

    #[test]
    fn the_swept_hull_reaches_about_165_px_from_the_hook_at_the_clamp() {
        // Spec section 2: cord 150 + charm 110 at sin 28° = 122 px, plus half the charm's width.
        let lane = CharmLane::CockpitLeft;
        let size = body_size(CharmId::SapphireDrop, lane.charm_height());
        let hull = swept_hull(lane, size);
        let reach = hull.max.x - lane.hook().x;
        assert!((150.0..200.0).contains(&reach), "{reach}");
        assert!((reach - (lane.hook().x - hull.min.x)).abs() < 1.0, "symmetric");
        assert!(hull.max.y > lane.hook().y + lane.cord() + lane.charm_height() - 1.0);
        // CH6: under 2% of the envelope's area.
        let area = size.x * size.y;
        assert!(area < 0.02 * 1440.0 * 560.0, "{area}");
    }

    const GEAR: &[GlanceZone] = &[GlanceZone {
        name: "gear",
        xywh: [-120.0, -200.0, 240.0, 300.0],
    }];
    const NEAR_GEAR: &[GlanceZone] = &[GlanceZone {
        name: "speed",
        xywh: [-420.0, -250.0, 120.0, 120.0],
    }];

    #[test]
    fn the_lane_gate_fails_a_synthetic_dash_whose_hull_touches_a_glance_zone() {
        let clear = CharmDecl {
            cockpit: Some(CharmLane::CockpitLeft),
            cockpit_glance: GEAR,
            ..CharmDecl::NONE
        };
        assert_eq!(check_lanes(ClusterTheme::LiquidGlass, &clear), Ok(()));
        let overlap = CharmDecl {
            cockpit_glance: NEAR_GEAR,
            ..clear
        };
        assert!(
            matches!(
                check_lanes(ClusterTheme::LiquidGlass, &overlap),
                Err(LaneError::Overlap { zone: "speed", .. })
            ),
            "{:?}",
            check_lanes(ClusterTheme::LiquidGlass, &overlap)
        );
        // 24 px of margin: a zone 10 px past the bare hull still fails.
        let hull = swept_hull(
            CharmLane::CockpitLeft,
            body_size(CharmId::SapphireDrop, CharmLane::CockpitLeft.charm_height()),
        );
        let x = hull.max.x + 10.0;
        let leaked: &'static [GlanceZone] = Box::leak(Box::new([GlanceZone {
            name: "shift",
            xywh: [x, -300.0, 40.0, 40.0],
        }]));
        let margin = CharmDecl {
            cockpit_glance: leaked,
            ..clear
        };
        assert!(matches!(
            check_lanes(ClusterTheme::LiquidGlass, &margin),
            Err(LaneError::Overlap { zone: "shift", .. })
        ));
        assert_eq!(
            check_lanes(
                ClusterTheme::LiquidGlass,
                &CharmDecl {
                    cockpit_glance: &[],
                    ..clear
                }
            ),
            Err(LaneError::NoGlanceZones { view: View::Cockpit })
        );
        assert_eq!(
            check_lanes(ClusterTheme::BoschDdu, &clear),
            Err(LaneError::NotFit { view: View::Cockpit })
        );
        let wrong = CharmDecl {
            hood: Some(CharmLane::CockpitRight),
            hood_glance: GEAR,
            ..CharmDecl::NONE
        };
        assert!(matches!(
            check_lanes(ClusterTheme::AuroraVeil, &wrong),
            Err(LaneError::WrongView { .. })
        ));
        let hood3d = CharmDecl {
            hood: Some(CharmLane::HoodLeft),
            hood_glance: GEAR,
            ..CharmDecl::NONE
        };
        assert!(matches!(
            check_lanes(ClusterTheme::LiquidGlass, &hood3d),
            Err(LaneError::SpriteInHood { .. })
        ));
    }

    #[test]
    fn a_3d_dash_offers_nothing_in_the_hood_and_a_2d_dash_does() {
        let decl = CharmDecl {
            cockpit: Some(CharmLane::CockpitLeft),
            hood: Some(CharmLane::HoodRight),
            ..CharmDecl::NONE
        };
        assert!(offered(ClusterTheme::LiquidGlass, View::Cockpit, &decl).is_some());
        assert!(offered(ClusterTheme::LiquidGlass, View::Hood, &decl).is_none());
        assert!(offered(ClusterTheme::AuroraVeil, View::Hood, &decl).is_some());
        assert!(offered(ClusterTheme::AuroraVeil, View::Chase, &decl).is_none());
        assert!(offered(ClusterTheme::BoschDdu, View::Cockpit, &decl).is_none(), "a no");
    }

    #[test]
    fn the_style_falls_back_to_the_first_charm_and_steps_within_the_dash() {
        let mut cfg = AppConfig::default();
        let t = ClusterTheme::AmgMbuxSuperscreen;
        let f = fit(t).copied().expect("a yes");
        assert_eq!(chosen(&cfg, t, &f), Some(CharmId::BrandFob));
        cfg.set_charm_style(t, CharmId::Omamori);
        assert_eq!(chosen(&cfg, t, &f), Some(CharmId::BrandFob), "not offered: the first");
        cfg.set_charm_style(t, CharmId::SapphireDrop);
        assert_eq!(chosen(&cfg, t, &f), Some(CharmId::SapphireDrop));
        assert_eq!(step_charm(f.charms, CharmId::SapphireDrop, 1), Some(CharmId::BrandFob));
        assert_eq!(step_charm(f.charms, CharmId::BrandFob, -1), Some(CharmId::SapphireDrop));
        assert_eq!(step_charm(&[], CharmId::BrandFob, 1), None);
    }

    fn settle(p: &mut Pendulum, lat: f32, long: f32, swing: CharmSwing, seconds: f32) {
        let dt = 1.0 / 120.0;
        for _ in 0..(seconds / dt) as u32 {
            p.update(lat, long, swing, dt);
        }
    }

    #[test]
    fn a_right_hander_swings_the_charm_left_to_atan_of_the_g() {
        let mut p = Pendulum::new();
        settle(&mut p, 0.4, 0.0, CharmSwing::Full, 8.0);
        let want = (-0.4f32).atan();
        assert!((p.angle() - want).abs() < 1e-3, "{} vs {want}", p.angle());
        assert!(p.angle() < 0.0, "to the left of the screen (ACCEL_X_CABIN_SIGN = 1)");
        p.rest();
        assert_eq!(
            (p.angle(), p.angular_velocity(), p.fore(), p.rock()),
            (0.0, 0.0, 0.0, 0.0)
        );
    }

    #[test]
    fn the_clamp_holds_without_a_bounce_in_each_preset() {
        for (swing, deg) in [(CharmSwing::Full, 28.0f32), (CharmSwing::Calm, 18.0)] {
            let clamp = deg.to_radians();
            let mut p = Pendulum::new();
            let mut hit = false;
            for _ in 0..600 {
                p.update(-3.0, 0.0, swing, 1.0 / 120.0);
                assert!(p.angle() <= clamp + 1e-6, "{swing:?}: {}", p.angle().to_degrees());
                if (p.angle() - clamp).abs() < 1e-6 {
                    hit = true;
                    assert!(p.angular_velocity().abs() < 1e-6, "velocity zeroed at the clamp");
                }
                if hit {
                    assert!(
                        (p.angle() - clamp).abs() < 1e-4,
                        "{swing:?}: stays on the clamp, no bounce back"
                    );
                }
            }
            assert!(hit, "{swing:?} reaches its clamp under 3 g");
        }
    }

    #[test]
    fn full_swings_wider_and_rings_longer_than_calm_and_still_parks() {
        let peak = |swing| {
            let mut p = Pendulum::new();
            let mut peak = 0.0f32;
            for _ in 0..240 {
                p.update(-0.3, 0.0, swing, 1.0 / 120.0);
                peak = peak.max(p.angle());
            }
            peak
        };
        let target = 0.3f32.atan();
        assert!(peak(CharmSwing::Full) > peak(CharmSwing::Calm));
        assert!(peak(CharmSwing::Calm) > target, "Calm still overshoots a little");
        let mut p = Pendulum::new();
        settle(&mut p, 0.8, -0.8, CharmSwing::Still, 2.0);
        assert_eq!((p.angle(), p.fore(), p.scale()), (0.0, 0.0, 1.0));
    }

    #[test]
    fn braking_swings_it_away_smaller_and_acceleration_brings_it_back_larger() {
        let mut p = Pendulum::new();
        settle(&mut p, 0.0, -1.2, CharmSwing::Full, 6.0);
        assert!(p.fore() > 0.0);
        assert!(
            p.scale() < 1.0 && p.scale() >= 1.0 - FORE_SHRINK - 1e-6,
            "{}",
            p.scale()
        );
        assert_eq!(p.pitch_row(), PitchRow::Away);
        let mut p = Pendulum::new();
        settle(&mut p, 0.0, 1.2, CharmSwing::Full, 6.0);
        assert!(p.scale() > 1.0 && p.scale() <= 1.0 + AFT_GROW + 1e-6, "{}", p.scale());
        assert_eq!(p.pitch_row(), PitchRow::Toward);
    }

    #[test]
    fn the_rock_stays_within_six_degrees_and_hostile_g_stays_finite() {
        let mut p = Pendulum::new();
        let rock = ROCK_MAX_DEG.to_radians();
        for i in 0..2000 {
            let g = if (i / 50) % 2 == 0 { 4.0 } else { -4.0 };
            p.update(g, -g, CharmSwing::Full, 1.0 / 60.0);
            assert!(p.rock().abs() <= rock + 1e-6);
        }
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1e30] {
            p.update(bad, bad, CharmSwing::Full, 1.0 / 60.0);
            p.update(0.2, 0.1, CharmSwing::Calm, bad);
            assert!(p.angle().is_finite() && p.fore().is_finite() && p.rock().is_finite());
            assert!(p.scale().is_finite());
        }
    }

    #[test]
    fn the_swing_is_the_same_at_60_and_144_hz() {
        let run = |hz: f32| {
            let mut p = Pendulum::new();
            let dt = 1.0 / hz;
            for _ in 0..(hz * 0.5) as u32 {
                p.update(-0.25, 0.0, CharmSwing::Full, dt);
            }
            p.angle()
        };
        assert!((run(60.0) - run(144.0)).abs() < 2e-3, "{} vs {}", run(60.0), run(144.0));
    }

    #[test]
    fn no_charm_ink_is_red_amber_lit_or_crushed() {
        for c in CharmId::ALL {
            for hex in ink_hex(c).into_iter().chain([ROUNDEL_HEX]) {
                let col = Color::rgb_u32(hex);
                let o = col.to_oklch();
                let warm = o.h <= 100.0 || o.h >= 340.0;
                assert!(
                    !(warm && o.c > 0.06),
                    "{c:?} #{hex:06X}: red or amber (h {} c {})",
                    o.h,
                    o.c
                );
                assert!(col.contrast_on_black() < 7.0, "{c:?} #{hex:06X}: 7:1 or more on black");
                assert!(col.luminance() <= 0.6, "{c:?} #{hex:06X}: over 60% of a white gear");
                assert!(col.luminance() >= NEAR_BLACK_FLOOR, "{c:?} #{hex:06X}: crushed");
            }
        }
    }

    #[test]
    fn a_charm_tint_that_matches_the_shift_colour_turns_neutral() {
        let blue_shift = Color::rgb_u32(0x3F6FD0);
        let ink = ink(CharmId::SapphireDrop, blue_shift);
        assert!(ink.body.to_oklch().c < 0.01, "the sapphire matches a blue shift light");
        let white_shift = ink_hex(CharmId::SapphireDrop).map(Color::rgb_u32);
        let kept = super::ink(CharmId::SapphireDrop, Color::WHITE);
        assert_eq!(kept.body, white_shift[1], "a neutral shift light changes nothing");
    }

    #[test]
    fn sprite_frames_tile_the_atlas_inside_8192_px() {
        assert_eq!(SPRITE_ATLAS_PX, (3072, 2304));
        let front = SpriteAtlas::frame_uv(0.0, PitchRow::Level);
        assert!((front.min.x - 0.0).abs() < 1e-6 && (front.min.y - 3.0 / 9.0).abs() < 1e-6);
        let last = SpriteAtlas::frame_uv(-10f32.to_radians(), PitchRow::Away);
        assert!(
            (last.max.x - 1.0).abs() < 1e-6 && (last.max.y - 1.0).abs() < 1e-6,
            "{last:?}"
        );
    }
}
