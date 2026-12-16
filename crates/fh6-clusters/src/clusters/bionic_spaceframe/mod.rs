//! Bionic Spaceframe (`ClusterTheme::BionicSpaceframe`), catalog row 39: Hypercar category, Race
//! Dash family, cockpit, target `inspired` (the Czinger 21C's 3D-printed node chassis).
//!
//! The whole dash is one printed casting (board v3, R0 PASS 2026-12-16): Michell torque-wheel
//! members on two log-spiral families r = r₀ e^(±θ) (r₀ 176, n = 8) smooth-unioned into webbed
//! nodes, a Warren-truss beam across the top, the hub ring round the gear, two hexagon modules
//! (speed left, tiles right), four tyre nodes, the lamp bar and two column-mount pads. The casting
//! is the Blender render (`assets/clusters/bionic_spaceframe/plate_cockpit_k{0,1,2}.png`, recipe
//! `tools/asset-forge/src/recipes/bionic_spaceframe.rs`), one render per key-light azimuth
//! (−135°, −160°, −110°) crossfaded by the virtual light; without the files it draws a flat
//! procedural frame.
//!
//! The rev indication is built into the casting (the rev-limiter law): the beam's ten smoked
//! window lenses are the only rev display. They light outside-in in `primary`, all ten take the
//! steady shift lamp at the shift point (with the gear's double hexagon, RL20), and on the limiter
//! they hold that steady colour while one part strobes: a 32 px turned lens in the hub ring's top
//! boss, white-hot on its on-phase, dark off (RL13, R0). The hub ring carries a steady
//! shift-colour reflection on the limiter.
//!
//! Glance ranks:
//! 1. The gear (Saira Condensed 800, cap [`g::GEAR_CAP`]) in its double hexagon; the beam windows.
//! 2. Tabular speed in the left hexagon module, its unit under it.
//! 3. The four tyre nodes (temperatures in thermal steps, a slip outline at 0.8 of the grip
//!    limit and `warning` past it); the right module's three tiles (lap, last, best in an event;
//!    power, boost and trip in free roam).
//! 4. The lamps: SPIN and LOCK (derived, labelled MODEL), FUEL (only once the fuel moves), LIM.
//! 5. The plate text (performance index and drivetrain), the logo zone on the right pad.
//!
//! Motion: the light swings 25° with lateral G and the casting shifts ±4 px with it; a gear change
//! (never into or out of N or R) sends a white load-path glint along the spiral members from the
//! hub to the mounts (upshift) or back (downshift).
//!
//! Telemetry: rpm, the shift point, the limiter latch, gear, speed, lateral and longitudinal G,
//! power, boost, throttle, brake, drivetrain and the performance index are read; tyre
//! temperatures, combined slip, the slip ratios, fuel and the race fields are read with the
//! units and fallbacks of `BoschDdu`'s race module (real-game check C). The trip is this dash's
//! own (speed over time since it was built); the performance index line falls back to the
//! drivetrain alone when the index is not in 1..=999.
//!
//! Zone table (local 4K px around the cockpit anchor (1920, 1835); the envelope is
//! x −720..720, y −320..240):
//!
//! | Zone | Element | Geometry |
//! |---|---|---|
//! | Z5 | casting | the whole envelope (plate 1440 x 560 from (−720, −320)) |
//! | Z1 | beam windows | ten trapezoids, centres x −468 + 104 i, y −278 − sag, 38 px tall |
//! | Z1 | limiter strobe | lens r 12 in the hub ring's top boss (0, −176) |
//! | Z1 | gear | double hexagon r 150 / 142 round (0, 0), cap 232 |
//! | Z2 | speed | cap middle (−390, −16), cap 104; unit cap top at y 60 |
//! | Z3 | tiles | x 390, rows at y −62, 4, 70 (label cap 13, value cap 27) |
//! | Z3 | tyre nodes | r 27 at (±240.8, ∓99.7) and (±240.8, 99.7) |
//! | Z4 | lamps | 84 x 30 pills at x −285, −78, 78, 285, y 205 |
//! | Z5 | plate text | (−470, 202), cap 13 |
//! | Z5 | logo zone | x 400..540, y 178..214 |
//!
//! Hood: the cockpit layout at [`HOOD_SCALE`] round the hood anchor (a cockpit dash).
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::lap::{lap_text, RaceFields};
use crate::common::race::{abs_condition, tc_condition};
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use core::fmt::Write as _;
use fh6_kit::cluster::Setup;
use fh6_kit::math::finite_or;
use fh6_kit::{
    deg, vec2, Align, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gear, Glow, Gradient, Hysteresis, ImageId,
    ImagePaint, Layout, Logo, LogoZone, Painter, Palette, PowerUnit, Rect, Shape, SpeedUnit, StackStr, Stroke,
    TextStyle, Tokens, VAlign, Vec2, View,
};

/// The beam's window lenses (the rev display).
const WINDOWS: usize = 10;
/// Scale of the layout in the hood view.
const HOOD_SCALE: f32 = 0.7;
/// The casting's parallax at full swing (px).
const PARALLAX: f32 = 4.0;
/// The plate's key-light azimuths (degrees, screen convention): rest, then the swing keys.
const BAKED_LIGHTS: [f32; 3] = [-135.0, -160.0, -110.0];
/// Hysteresis under the shift rpm before the windows release the shift lamp (tokens
/// `revStages.hysteresisRpm`).
const SHIFT_HYST_RPM: f32 = 120.0;
/// The strobe lens's white-hot core (R0: #FFE8EC, no saturated red) and its centre.
const STROBE_HOT: [u8; 3] = [255, 232, 236];
const STROBE_CORE: [u8; 3] = [255, 246, 247];
/// The unlit strobe lens (dark smoked glass over the plate's piano-black lens).
const STROBE_DARK: [u8; 3] = [11, 12, 14];
/// The hub ring's steady shift-colour reflection on the limiter (alpha at its peak).
const HUB_REFLECTION: f32 = 0.16;
/// The load-path glint: speed along the members (px/s), its head and tail lengths (px), its
/// peak alpha (a non-emissive white, R0).
const GLINT_SPEED: f32 = 4000.0;
const GLINT_HEAD: f32 = 16.0;
const GLINT_TAIL: f32 = 120.0;
const GLINT_ALPHA: f32 = 0.55;
/// Points on each glint path.
const GLINT_N: usize = 40;
/// Tyre temperatures: Forza titles have sent °F (`BoschDdu`'s race module, check C).
const TYRE_TEMP_IN_F: bool = true;
/// Thermal step edges (°C): cold, working, hot, overheated (as `BoschDdu`).
const THERMAL_HOT_C: f32 = 100.0;
const THERMAL_HYST_C: f32 = 1.5;
/// A tyre's combined slip: the outline shows from 0.8 of the grip limit and turns `warning` past
/// it (1.0 = the limit).
const SLIP_OUTLINE: f32 = 0.8;
const SLIP_LIMIT: f32 = 1.0;
/// Tyre readout hysteresis (degrees shown).
const TEMP_HYST: f32 = 0.6;
/// Fuel under this share lights FUEL, once the fuel has moved from where it was first seen.
const FUEL_LOW: f32 = 0.1;
const FUEL_MOVED: f32 = 0.005;
/// Below this speed the derived lamps stay dark (m/s).
const LAMP_MIN_SPEED_MS: f32 = 4.0;
/// psi per bar.
const PSI_PER_BAR: f32 = 14.503_774;
/// Watts per horsepower.
const W_PER_HP: f32 = 745.7;
/// Metres per mile.
const M_PER_MI: f32 = 1609.344;
/// After a gap this long (s) the dash shows the engaged gear at rest.
const RESUME_DT: f32 = 0.09;
/// The mounts' print and the lamps' ink.
const PLATE_INK: [u8; 3] = [122, 127, 135];
const LAMP_OFF: [u8; 3] = [11, 12, 14];
const LAMP_OFF_INK: [u8; 3] = [110, 115, 122];
const MODEL_INK: [u8; 3] = [154, 160, 168];
const TYRE_RIM: [u8; 3] = [92, 98, 106];
const HEX_RIM: [[u8; 3]; 2] = [[138, 144, 152], [74, 79, 87]];
const END_ARC: [u8; 3] = [118, 123, 131];
const TILE_RULE: [u8; 3] = [42, 46, 53];

/// An opaque sRGB colour.
fn c8([r, g, b]: [u8; 3]) -> Color {
    Color::srgb8(r, g, b, 255)
}

/// Geometry (local px round the cockpit anchor), from board v3 and the plate recipe.
mod g {
    use fh6_kit::{vec2, Rect, Vec2};

    /// The spiral base radius and the two outer rings (r₀ e^(π/8), r₀ e^(π/4)).
    pub const R0: f32 = 176.0;
    /// The beam's sag at `x` (its edges are two shallow arcs).
    pub fn sag(x: f32) -> f32 {
        6.0 * (1.0 - (x / 600.0) * (x / 600.0))
    }
    /// Window centre x of window `i`.
    pub fn window_x(i: usize) -> f32 {
        -468.0 + i as f32 * 104.0
    }
    /// Window half-widths (top, bottom) of window `i`: the Warren truss alternates.
    pub fn window_half(i: usize) -> (f32, f32) {
        if i % 2 == 0 {
            (26.0, 56.0)
        } else {
            (56.0, 26.0)
        }
    }
    /// Window half-height and corner radius.
    pub const WINDOW_HALF_H: f32 = 19.0;
    pub const WINDOW_R: f32 = 7.0;
    /// Points per rounded corner.
    pub const CORNER_PTS: usize = 6;
    /// The limiter strobe lens: centre, lens radius, glow radius.
    pub const STROBE: Vec2 = vec2(0.0, -R0);
    pub const STROBE_R: f32 = 12.0;
    pub const STROBE_GLOW_R: f32 = 16.0;
    /// The hub ring.
    pub const HUB_R: f32 = 170.0;
    pub const HUB_W: f32 = 26.0;
    /// The gear's double hexagon and the gear.
    pub const HEX_OUTER: f32 = 150.0;
    pub const HEX_INNER: f32 = 142.0;
    pub const GEAR: Vec2 = vec2(0.0, 0.0);
    pub const GEAR_CAP: f32 = 232.0;
    /// The hexagon modules' centres.
    pub const SPD: Vec2 = vec2(-390.0, 0.0);
    pub const TIL: Vec2 = vec2(390.0, 0.0);
    /// Speed and its unit.
    pub const SPEED: Vec2 = vec2(-390.0, -16.0);
    pub const SPEED_CAP: f32 = 104.0;
    pub const UNIT: Vec2 = vec2(-390.0, 60.0);
    pub const UNIT_CAP: f32 = 15.0;
    /// Tiles: the first row's label baseline, the row pitch, the value's baseline under its label.
    pub const TILE_Y0: f32 = -62.0;
    pub const TILE_PITCH: f32 = 66.0;
    pub const TILE_VALUE_DY: f32 = 34.0;
    pub const TILE_LABEL_CAP: f32 = 13.0;
    pub const TILE_VALUE_CAP: f32 = 27.0;
    pub const TILE_RULE_HALF: f32 = 58.0;
    /// Tyre nodes: FL, FR, RL, RR, with their radius and the digits' cap.
    pub const TYRES: [Vec2; 4] = [
        vec2(-240.81, -99.747),
        vec2(240.81, -99.747),
        vec2(-240.81, 99.747),
        vec2(240.81, 99.747),
    ];
    pub const TYRE_R: f32 = 27.0;
    pub const TYRE_CAP: f32 = 19.0;
    /// Lamps: SPIN, FUEL, LIM, LOCK.
    pub const LAMPS: [Vec2; 4] = [
        vec2(-285.0, 205.0),
        vec2(-78.0, 205.0),
        vec2(78.0, 205.0),
        vec2(285.0, 205.0),
    ];
    pub const LAMP: Vec2 = vec2(84.0, 30.0);
    pub const LAMP_CAP: f32 = 14.0;
    pub const MODEL_DY: f32 = 33.0;
    pub const MODEL_CAP: f32 = 10.0;
    /// The plate text on the left pad (cap middle) and the logo zone on the right pad.
    pub const PLATE_TEXT: Vec2 = vec2(-470.0, 196.0);
    pub const PLATE_CAP: f32 = 13.0;
    pub const LOGO: Rect = Rect {
        min: vec2(400.0, 178.0),
        max: vec2(540.0, 214.0),
    };
    /// The beam's lens end arcs.
    pub const END_X: f32 = 610.0;
    pub const END_Y: [f32; 2] = [-306.0, -240.0];
    /// The glint paths' mounts (the column pads).
    pub const PADS: [Vec2; 2] = [vec2(-470.0, 196.0), vec2(470.0, 196.0)];
}

/// Faces resolved at build time.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    digits: FontId,
    label: FontId,
    role_display: FontId,
    wide: FontId,
}

/// A rounded window outline (four corners of [`g::CORNER_PTS`] points).
type WindowPts = [Vec2; 4 * g::CORNER_PTS];

/// The window outline of window `i`: the trapezoid's corners rounded by [`g::WINDOW_R`].
fn window_outline(i: usize) -> WindowPts {
    let cx = g::window_x(i);
    let cy = -278.0 - g::sag(cx);
    let (a, b) = g::window_half(i);
    let h = g::WINDOW_HALF_H;
    // Corners clockwise from top-left (screen y down).
    let corners = [
        vec2(cx - a, cy - h),
        vec2(cx + a, cy - h),
        vec2(cx + b, cy + h),
        vec2(cx - b, cy + h),
    ];
    let mut out = [Vec2::ZERO; 4 * g::CORNER_PTS];
    for k in 0..4 {
        let prev = corners[(k + 3) % 4];
        let at = corners[k];
        let next = corners[(k + 1) % 4];
        let u = (prev - at).normalize_or_zero();
        let v = (next - at).normalize_or_zero();
        // The corner's interior angle and the tangent distance for a fillet of radius r.
        let cos = u.dot(v).clamp(-1.0, 1.0);
        let half = cos.acos() * 0.5;
        let t = g::WINDOW_R / half.tan().max(1e-3);
        let p0 = at + u * t;
        let p1 = at + v * t;
        let bis = (u + v).normalize_or_zero();
        let c = at + bis * (g::WINDOW_R / half.sin().max(1e-3));
        let a0 = (p0.y - c.y).atan2(p0.x - c.x);
        let mut a1 = (p1.y - c.y).atan2(p1.x - c.x);
        // The short way round (a convex corner turns by less than half a turn).
        let mut d = a1 - a0;
        if d > core::f32::consts::PI {
            d -= core::f32::consts::TAU;
        } else if d < -core::f32::consts::PI {
            d += core::f32::consts::TAU;
        }
        a1 = a0 + d;
        for j in 0..g::CORNER_PTS {
            let s = j as f32 / (g::CORNER_PTS - 1) as f32;
            let ang = a0 + (a1 - a0) * s;
            out[k * g::CORNER_PTS + j] = c + vec2(ang.cos(), ang.sin()) * g::WINDOW_R;
        }
    }
    out
}

/// A screen point at radius `r` and math angle `deg_ccw` (counter-clockwise from +x, y down).
fn pol(r: f32, deg_ccw: f32) -> Vec2 {
    let a = deg_ccw.to_radians();
    vec2(r * a.cos(), -r * a.sin())
}

/// The spiral r = r₀ e^t at math angle `m`·45° + `sg`·t (radians), t from 0 to π/8.
fn spiral_point(m: i32, sg: f32, t: f32) -> Vec2 {
    let r = g::R0 * t.exp();
    pol(r, m as f32 * 45.0 + sg * t.to_degrees())
}

/// A glint path: along one spiral member from the hub ring to a tyre node, then straight to a
/// mount, as [`GLINT_N`] points with their arc lengths.
#[derive(Debug, Clone, Copy, PartialEq)]
struct GlintPath {
    pts: [Vec2; GLINT_N],
    s: [f32; GLINT_N],
}

impl GlintPath {
    fn new(m: i32, sg: f32, mount: Vec2) -> Self {
        let mut pts = [Vec2::ZERO; GLINT_N];
        let spiral_n = GLINT_N * 3 / 4;
        let t1 = core::f32::consts::PI / 8.0;
        for (k, p) in pts.iter_mut().enumerate().take(spiral_n) {
            *p = spiral_point(m, sg, t1 * k as f32 / (spiral_n - 1) as f32);
        }
        let node = pts[spiral_n - 1];
        let rest = GLINT_N - spiral_n;
        for k in 0..rest {
            let s = (k + 1) as f32 / rest as f32;
            pts[spiral_n + k] = node + (mount - node) * s;
        }
        let mut s = [0.0; GLINT_N];
        for k in 1..GLINT_N {
            s[k] = s[k - 1] + (pts[k] - pts[k - 1]).length();
        }
        Self { pts, s }
    }

    fn length(&self) -> f32 {
        self.s[GLINT_N - 1]
    }
}

/// The glint's intensity at arc length `s` for a head at `head` moving in direction `dir`
/// (+1 outward, −1 inward): a sharp front and a long Gaussian tail.
fn glint_intensity(s: f32, head: f32, dir: f32) -> f32 {
    let t = (s - head) * dir;
    if t > 0.0 {
        (-(t / GLINT_HEAD) * (t / GLINT_HEAD)).exp()
    } else {
        (-(t / GLINT_TAIL) * (t / GLINT_TAIL)).exp()
    }
}

/// The glint in flight: started by a gear change between forward gears.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Glint {
    /// Seconds since it started; `None` when none is in flight.
    age: Option<f32>,
    /// +1 outward (upshift), −1 inward (downshift).
    dir: f32,
}

impl Glint {
    fn start(&mut self, upshift: bool) {
        self.age = Some(0.0);
        self.dir = if upshift { 1.0 } else { -1.0 };
    }

    /// Advances; the glint ends once its tail has left a path of length `len`.
    fn update(&mut self, dt: f32, len: f32) {
        if let Some(age) = self.age {
            let age = age + dt.max(0.0);
            self.age = (age * GLINT_SPEED <= len + 2.5 * GLINT_TAIL).then_some(age);
        }
    }

    /// The head's arc length on a path of length `len`.
    fn head(&self, len: f32) -> Option<f32> {
        self.age.map(|age| {
            let d = age * GLINT_SPEED;
            if self.dir > 0.0 {
                d
            } else {
                len - d
            }
        })
    }
}

/// A tyre temperature in °C from the packet.
fn tyre_c(raw: f32) -> f32 {
    let raw = finite_or(raw, 0.0);
    if TYRE_TEMP_IN_F {
        (raw - 32.0) * (5.0 / 9.0)
    } else {
        raw
    }
}

/// The performance index line: `PI 900 · AWD`, or the drivetrain alone when the index is not in
/// 1..=999 (the class and the index are not yet checked against the real game, check C).
fn plate_text(pi: i32, drivetrain: i32) -> StackStr<24> {
    let mut s = StackStr::new();
    let dt = match drivetrain {
        0 => "FWD",
        1 => "RWD",
        2 => "AWD",
        _ => "",
    };
    if (1..=999).contains(&pi) {
        let _ = write!(s, "PI {pi}");
        if !dt.is_empty() {
            let _ = write!(s, " \u{b7} {dt}");
        }
    } else {
        let _ = write!(s, "{dt}");
    }
    s
}

/// The right module's tiles: label and value per row.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tiles {
    labels: [StackStr<12>; 3],
    values: [StackStr<16>; 3],
}

impl Tiles {
    fn new() -> Self {
        Self {
            labels: [StackStr::new(); 3],
            values: [StackStr::new(); 3],
        }
    }
}

/// The Bionic Spaceframe cluster.
#[derive(Debug, Clone)]
pub struct BionicSpaceframe {
    faces: Faces,
    own_faces: Faces,
    palette: Palette,
    view: View,
    light: VirtualLight,
    light_moving: bool,
    shift: ShiftLights,
    gear: HeroGear,
    speed: TabularSpeed,
    /// The plate, three light keys, when all load.
    plate: Option<[ImageId; 3]>,
    envelope: Rect,
    tracking: f32,
    windows: [WindowPts; WINDOWS],
    glint_paths: [GlintPath; 2],
    glint: Glint,
    prev_gear: Gear,
    fresh: bool,
    race_on: bool,
    no_shift_cue: bool,
    unit: SpeedUnit,
    /// Tyres: shown temperature, hysteresis, hot latch and combined slip.
    tyre_shown: [i64; 4],
    tyre_hyst: [Hysteresis; 4],
    tyre_hot: [bool; 4],
    tyre_slip: [f32; 4],
    tyres_sent: bool,
    /// Lamps: SPIN, FUEL, LIM, LOCK.
    lamps: [bool; 4],
    fuel_first: Option<f32>,
    fuel_moved: bool,
    tiles: Tiles,
    trip_m: f32,
    power_shown: Hysteresis,
    plate_text: StackStr<24>,
    pi: i32,
    drivetrain: i32,
    logo: Logo,
}

impl BionicSpaceframe {
    /// Builds the cluster: faces, components and the optional Blender plate.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let label = setup
            .fonts
            .find("Saira SemiCondensed", 600, false)
            .or_else(|| setup.fonts.find("Saira Semi Condensed", 600, false))
            .unwrap_or(text);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 800, false).unwrap_or(display),
            digits: setup.fonts.find("Saira Condensed", 700, false).unwrap_or(display),
            label,
            role_display: display,
            wide: setup.fonts.role(FontRole::Wide),
        };
        let mut load = |rel: &str| {
            setup.assets.and_then(|a| {
                let path = a.join(rel);
                path.is_file()
                    .then(
                        || match setup.images.load_file(setup.device, setup.queue, &path, None) {
                            Ok(id) => Some(id),
                            Err(e) => {
                                // A corrupt plate falls back to the procedural frame; say so once.
                                tracing::warn!("BionicSpaceframe: {} not loaded: {e}", path.display());
                                None
                            }
                        },
                    )
                    .flatten()
            })
        };
        let plate = match (
            load("clusters/bionic_spaceframe/plate_cockpit_k0.png"),
            load("clusters/bionic_spaceframe/plate_cockpit_k1.png"),
            load("clusters/bionic_spaceframe/plate_cockpit_k2.png"),
        ) {
            (Some(a), Some(b), Some(c)) => Some([a, b, c]),
            _ => None,
        };
        let mut windows = [[Vec2::ZERO; 4 * g::CORNER_PTS]; WINDOWS];
        for (i, w) in windows.iter_mut().enumerate() {
            *w = window_outline(i);
        }
        Self {
            faces,
            own_faces: faces,
            palette: Palette::family(t, "raceDash"),
            view: View::Cockpit,
            light: VirtualLight::new(t),
            light_moving: false,
            shift: ShiftLights::new(WINDOWS as u32),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            plate,
            envelope: t.layout.cockpit_envelope,
            tracking: t.type_scale.label_tracking,
            windows,
            // The two members that run from the hub's sides down to the rear tyre nodes and on
            // to the column mounts: m = 4 on the + family (left), m = 0 on the − family (right).
            glint_paths: [GlintPath::new(4, 1.0, g::PADS[0]), GlintPath::new(0, -1.0, g::PADS[1])],
            glint: Glint::default(),
            prev_gear: Gear::Neutral,
            fresh: true,
            race_on: false,
            no_shift_cue: false,
            unit: SpeedUnit::Mph,
            tyre_shown: [0; 4],
            tyre_hyst: [Hysteresis::new(0.0, TEMP_HYST); 4],
            tyre_hot: [false; 4],
            tyre_slip: [0.0; 4],
            tyres_sent: false,
            lamps: [false; 4],
            fuel_first: None,
            fuel_moved: false,
            tiles: Tiles::new(),
            trip_m: 0.0,
            power_shown: Hysteresis::new(0.0, 5.0),
            plate_text: StackStr::new(),
            pi: i32::MIN,
            drivetrain: i32::MIN,
            logo: Logo::default(),
        }
    }

    /// The casting's parallax (−1..1) from the light's swing.
    fn parallax(&self) -> f32 {
        ((self.light.angle() - deg(BAKED_LIGHTS[0])) / deg(25.0)).clamp(-1.0, 1.0)
    }

    /// True when the windows show the shift state (not in the top gear or a no-cue car, RL17).
    fn shift_state(&self) -> bool {
        self.shift.over_shift() && !self.no_shift_cue
    }

    fn update_tyres(&mut self, input: &FrameInput<'_>, snap: bool) {
        let tm = input.telemetry;
        let raw = [tm.tire_temp_fl, tm.tire_temp_fr, tm.tire_temp_rl, tm.tire_temp_rr];
        self.tyre_slip = [
            finite_or(tm.tire_combined_slip_fl, 0.0).abs(),
            finite_or(tm.tire_combined_slip_fr, 0.0).abs(),
            finite_or(tm.tire_combined_slip_rl, 0.0).abs(),
            finite_or(tm.tire_combined_slip_rr, 0.0).abs(),
        ];
        self.tyres_sent = raw.iter().any(|&r| finite_or(r, 0.0) > 0.0);
        let fahrenheit = self.unit == SpeedUnit::Mph;
        for w in 0..4 {
            let c = tyre_c(raw[w]);
            let shown = if fahrenheit { c * 1.8 + 32.0 } else { c }.clamp(-99.0, 999.0);
            if snap {
                self.tyre_hyst[w] = Hysteresis::new(shown, TEMP_HYST);
            }
            self.tyre_shown[w] = self.tyre_hyst[w].update(shown);
            self.tyre_hot[w] = if self.tyre_hot[w] {
                c >= THERMAL_HOT_C - THERMAL_HYST_C
            } else {
                c >= THERMAL_HOT_C + THERMAL_HYST_C
            };
        }
    }

    fn update_lamps(&mut self, input: &FrameInput<'_>) {
        let tm = input.telemetry;
        let sig = input.signals;
        let moving = sig.speed_ms > LAMP_MIN_SPEED_MS;
        let rear = 0.5 * (finite_or(tm.tire_slip_ratio_rl, 0.0) + finite_or(tm.tire_slip_ratio_rr, 0.0));
        let front = 0.5 * (finite_or(tm.tire_slip_ratio_fl, 0.0) + finite_or(tm.tire_slip_ratio_fr, 0.0));
        let fuel = finite_or(tm.fuel, 0.0).clamp(0.0, 1.0);
        match self.fuel_first {
            None if fuel > 0.0 => self.fuel_first = Some(fuel),
            Some(first) if (first - fuel).abs() > FUEL_MOVED => self.fuel_moved = true,
            _ => {}
        }
        self.lamps = [
            moving && tc_condition(rear, sig.throttle),
            self.fuel_moved && fuel < FUEL_LOW,
            sig.on_limiter,
            moving && abs_condition(front, sig.brake),
        ];
    }

    fn update_tiles(&mut self, input: &FrameInput<'_>) {
        let tm = input.telemetry;
        let sig = input.signals;
        let race = RaceFields::read(tm);
        let t = &mut self.tiles;
        for s in &mut t.labels {
            s.clear();
        }
        for s in &mut t.values {
            s.clear();
        }
        if race.in_race() {
            let _ = write!(t.labels[0], "LAP {}", race.lap_shown().min(999));
            let _ = write!(t.values[0], "{}", lap_text(race.current_lap, 1).as_str());
            let _ = write!(t.labels[1], "LAST");
            let _ = write!(t.values[1], "{}", lap_text(race.last_lap, 1).as_str());
            let _ = write!(t.labels[2], "BEST");
            let _ = write!(t.values[2], "{}", lap_text(race.best_lap, 1).as_str());
            return;
        }
        let watts = finite_or(tm.power_watts, 0.0).max(0.0);
        let (power, unit) = match sig.power_unit {
            PowerUnit::Hp => (watts / W_PER_HP, "hp"),
            PowerUnit::Kw => (watts / 1000.0, "kW"),
        };
        let power = self.power_shown.update(power).clamp(0, 9999);
        let _ = write!(t.labels[0], "POWER");
        let _ = write!(t.values[0], "{power} {unit}");
        let psi = finite_or(tm.boost_psi, 0.0).max(0.0);
        let _ = write!(t.labels[1], "BOOST");
        if self.unit == SpeedUnit::Mph {
            let _ = write!(t.values[1], "{:.1} psi", psi.min(99.9));
        } else {
            let _ = write!(t.values[1], "{:.1} bar", (psi / PSI_PER_BAR).min(9.9));
        }
        let _ = write!(t.labels[2], "TRIP");
        let (trip, unit) = if self.unit == SpeedUnit::Mph {
            (self.trip_m / M_PER_MI, "mi")
        } else {
            (self.trip_m / 1000.0, "km")
        };
        let _ = write!(t.values[2], "{:.1} {unit}", trip.min(9999.9));
    }
}

impl Cluster for BionicSpaceframe {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = input.dt.max(0.0);
        let sig = *input.signals;
        let snap = self.fresh || sig.race_on != self.race_on || input.dt >= RESUME_DT;
        self.fresh = false;
        self.race_on = sig.race_on;
        self.palette = *input.palette;
        self.view = input.view;
        self.unit = sig.unit;
        self.no_shift_cue = sig.no_shift_cue;
        if input.fonts.display != self.faces.role_display {
            self.faces = if input.fonts.display == self.own_faces.role_display {
                self.own_faces
            } else {
                Faces {
                    gear: input.fonts.display,
                    digits: input.fonts.display,
                    role_display: input.fonts.display,
                    ..self.own_faces
                }
            };
        }
        self.faces.wide = input.fonts.wide;
        // The pad shows one logo: the brand, the name, or the brand when both are asked for
        // (the name then has no zone of its own on this casting).
        let zone = match input.logo.zone {
            LogoZone::Both => LogoZone::Brand,
            zone => zone,
        };
        if self.logo.zone != zone
            || self.logo.image != input.logo.image
            || self.logo.loading != input.logo.loading
            || self.logo.brand_name != input.logo.brand_name
            || self.logo.custom_name != input.logo.custom_name
        {
            self.logo.clone_from(input.logo);
            self.logo.zone = zone;
        }

        let before = self.light.angle();
        self.light.update(sig.g_lat, dt);
        self.light_moving = (self.light.angle() - before).abs() > 1e-5;
        self.shift.update_split(
            &sig,
            sig.on_limiter,
            SHIFT_HYST_RPM,
            &self.palette,
            input.t,
            dt,
            input.reduced_flash,
        );
        if snap {
            self.gear.snap(sig.gear);
            self.glint = Glint::default();
        } else {
            self.gear.update_on_limiter(sig.gear, sig.on_limiter, dt);
            // A glint on a change between forward gears only (never into or out of N or R).
            if sig.gear != self.prev_gear {
                if let (Gear::Forward(a), Gear::Forward(b)) = (self.prev_gear, sig.gear) {
                    self.glint.start(b > a);
                }
            }
        }
        self.prev_gear = sig.gear;
        let len = self.glint_paths[0].length().max(self.glint_paths[1].length());
        self.glint.update(dt, len);
        self.speed.update(sig.speed);

        self.trip_m += finite_or(sig.speed_ms, 0.0).max(0.0) * dt;
        let tm = input.telemetry;
        if tm.car_performance_index != self.pi || tm.drivetrain_type != self.drivetrain {
            self.pi = tm.car_performance_index;
            self.drivetrain = tm.drivetrain_type;
            self.plate_text = plate_text(self.pi, self.drivetrain);
        }
        self.update_tyres(input, snap);
        self.update_lamps(input);
        self.update_tiles(input);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let pal = self.palette;
        let scale = if self.view == View::Hood { HOOD_SCALE } else { 1.0 };
        let par = (-self.parallax() * PARALLAX).round();
        p.scoped(|p| {
            p.scale(scale);
            p.scoped(|p| {
                p.translate(vec2(par, 0.0));
                match self.plate {
                    Some(keys) => self.draw_plate(p, keys),
                    None => self.draw_frame(p),
                }
                self.draw_windows(p, &pal);
                self.draw_hub(p, &pal);
                self.draw_glint(p, &pal);
                self.draw_ends(p);
            });
            self.draw_gear(p, &pal);
            self.draw_speed(p, &pal);
            self.draw_tiles(p, &pal);
            self.draw_tyres(p, &pal);
            self.draw_lamps(p, &pal);
            self.draw_pads(p, &pal);
        });
    }

    fn animating(&self) -> bool {
        self.shift.animating() || self.gear.animating() || self.glint.age.is_some() || self.light_moving
    }
}

impl BionicSpaceframe {
    /// The Blender casting: the rest key under the crossfaded swing key.
    fn draw_plate(&self, p: &mut Painter<'_>, keys: [ImageId; 3]) {
        let light = self.light.angle();
        let (other, t) = if light < deg(BAKED_LIGHTS[0]) {
            (
                keys[1],
                (light - deg(BAKED_LIGHTS[0])) / deg(BAKED_LIGHTS[1] - BAKED_LIGHTS[0]),
            )
        } else {
            (
                keys[2],
                (light - deg(BAKED_LIGHTS[0])) / deg(BAKED_LIGHTS[2] - BAKED_LIGHTS[0]),
            )
        };
        let t = t.clamp(0.0, 1.0);
        let rect = self.envelope;
        let shape = Shape::rect(rect);
        p.fill(&shape, ImagePaint::new(keys[0], rect));
        if t > 1e-3 {
            p.fill(
                &shape,
                ImagePaint::new(other, rect).tint(Color::linear(1.0, 1.0, 1.0, t)),
            );
        }
    }

    /// The procedural frame (no plate): the beam, the hub ring, the spiral members, the hexagon
    /// modules, the tyre nodes and the pads in a flat dark satin.
    fn draw_frame(&self, p: &mut Painter<'_>) {
        let metal = Color::srgb8(46, 48, 52, 255);
        let rim = Color::srgb8(70, 73, 78, 255);
        let beam = Rect::from_points(vec2(-596.0, -316.0), vec2(596.0, -240.0));
        p.fill(&Shape::round_rect(beam, 12.0), metal);
        p.stroke(&Shape::round_rect(beam, 12.0), rim, Stroke::rim_px(1.0));
        for w in &self.windows {
            p.fill(&Shape::Polygon { points: w }, Color::srgb8(10, 11, 13, 255));
        }
        // Sixteen members: each spiral of both families from the hub ring to the first ring.
        for m in 0..8 {
            for sg in [1.0_f32, -1.0] {
                let mut last = spiral_point(m, sg, 0.0);
                for k in 1..=8 {
                    let at = spiral_point(m, sg, core::f32::consts::PI / 8.0 * k as f32 / 8.0);
                    p.fill(&Shape::line(last, at, 11.0 - k as f32 * 0.5), metal);
                    last = at;
                }
            }
        }
        p.fill(&Shape::ring(Vec2::ZERO, g::HUB_R, g::HUB_W), metal);
        for c in [g::SPD, g::TIL] {
            let hex = hexagon(c, 140.0);
            p.stroke(&Shape::Polygon { points: &hex }, metal, Stroke::new(12.0));
        }
        for c in g::TYRES {
            p.fill(&Shape::circle(c, 36.0), metal);
        }
        for c in g::PADS {
            p.fill(&Shape::capsule(c - vec2(94.0, 0.0), c + vec2(94.0, 0.0), 30.0), metal);
        }
        p.fill(&Shape::circle(g::STROBE, 16.0), metal);
    }

    /// The beam windows: outside-in in `primary`, all in the steady shift lamp at the shift point.
    fn draw_windows(&self, p: &mut Painter<'_>, pal: &Palette) {
        let lamp = pal.shift_lamp();
        let limiter = self.shift.strobing();
        for (i, w) in self.windows.iter().enumerate() {
            // The strip lights outside-in (ShiftLights' pod order); on the limiter every window
            // holds the steady lamp while only the hub lens strobes.
            let color = if limiter {
                lamp
            } else {
                match self.shift.color_of(i, pal) {
                    None => continue,
                    Some(_) if self.shift_state() => lamp,
                    Some(_) => pal.primary,
                }
            };
            let shape = Shape::Polygon { points: w };
            let c = vec2(g::window_x(i), -278.0 - g::sag(g::window_x(i)));
            p.glow(&shape, color, Glow::new(8.0, 0.28));
            p.fill(
                &shape,
                Gradient::radial(c, 52.0)
                    .stop(0.0, color.lerp(Color::WHITE, 0.25))
                    .stop(0.6, color)
                    .stop(1.0, color.fade(0.7)),
            );
        }
    }

    /// The hub ring's steady reflection on the limiter and the one strobing lens.
    fn draw_hub(&self, p: &mut Painter<'_>, pal: &Palette) {
        if !self.shift.strobing() {
            return;
        }
        let lamp = pal.shift_lamp();
        p.fill(
            &Shape::ring(Vec2::ZERO, g::HUB_R - 5.0, 22.0),
            Gradient::radial(Vec2::ZERO, g::HUB_R + 16.0)
                .stop(0.75, lamp.with_alpha(0.0))
                .stop(0.86, lamp.with_alpha(HUB_REFLECTION))
                .stop(1.0, lamp.with_alpha(0.0)),
        );
        // The strobe: the strip's own on-phase (10 Hz, or the 2 Hz breath with reduced flash),
        // read from the windows' state, drawn on the one 32 px lens only.
        let centre = WINDOWS / 2;
        match self.shift.color_of(centre, pal) {
            Some(c) => {
                let breath = if lamp.a > 1e-4 {
                    (c.a / lamp.a).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                p.fill(
                    &Shape::circle(g::STROBE, g::STROBE_GLOW_R),
                    Gradient::radial(g::STROBE, g::STROBE_GLOW_R)
                        .stop(0.0, Color::WHITE.fade(breath))
                        .stop(0.45, c8(STROBE_HOT).fade(breath))
                        .stop(1.0, c8(STROBE_HOT).with_alpha(0.0)),
                );
                p.fill(&Shape::circle(g::STROBE, 9.0), c8(STROBE_CORE).fade(breath));
            }
            None => p.fill(&Shape::circle(g::STROBE, g::STROBE_R), c8(STROBE_DARK)),
        }
    }

    /// The load-path glint along the two spiral members (a non-emissive white on the casting).
    fn draw_glint(&self, p: &mut Painter<'_>, pal: &Palette) {
        for path in &self.glint_paths {
            let len = path.length();
            let Some(head) = self.glint.head(len) else {
                return;
            };
            for k in 1..GLINT_N {
                let s = 0.5 * (path.s[k] + path.s[k - 1]);
                let i = glint_intensity(s, head, self.glint.dir);
                if i < 0.02 {
                    continue;
                }
                p.fill(
                    &Shape::line(path.pts[k - 1], path.pts[k], 7.0),
                    pal.roles.ink.with_alpha(GLINT_ALPHA * i),
                );
            }
        }
    }

    /// The beam's lens end arcs.
    fn draw_ends(&self, p: &mut Painter<'_>) {
        let r = (g::END_Y[1] - g::END_Y[0]) * 0.5;
        let cy = (g::END_Y[0] + g::END_Y[1]) * 0.5;
        for s in [-1.0_f32, 1.0] {
            let c = vec2(s * g::END_X, cy);
            let start = if s > 0.0 { deg(-90.0) } else { deg(90.0) };
            p.fill(&Shape::arc(c, r, 2.0, start, deg(180.0), Cap::Round), c8(END_ARC));
        }
    }

    /// The gear in its double hexagon (the hexagon takes the shift lamp at the shift point, RL20).
    fn draw_gear(&self, p: &mut Painter<'_>, pal: &Palette) {
        let lit = self.shift_state() || self.shift.strobing();
        let lamp = pal.shift_lamp();
        let outer = hexagon(g::GEAR, g::HEX_OUTER);
        let inner = hexagon(g::GEAR, g::HEX_INNER);
        let (c0, w0, c1) = if lit {
            (lamp, 4.0, lamp)
        } else {
            (c8(HEX_RIM[0]), 2.0, c8(HEX_RIM[1]))
        };
        p.stroke(&Shape::Polygon { points: &outer }, c0, Stroke::new(w0));
        p.stroke(&Shape::Polygon { points: &inner }, c1, Stroke::new(1.5));
        self.gear.draw(p, g::GEAR, self.faces.gear, g::GEAR_CAP, pal);
    }

    fn draw_speed(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        self.speed
            .draw(p, g::SPEED, self.faces.digits, g::SPEED_CAP, roles.ink, None);
        let unit = TextStyle::new(self.faces.label, g::UNIT_CAP)
            .paint(roles.ink_label)
            .tracking(self.tracking * 2.0)
            .align(Align::Center, VAlign::CapTop);
        p.text(g::UNIT, self.unit.label(), &unit);
    }

    fn draw_tiles(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let label = TextStyle::new(self.faces.label, g::TILE_LABEL_CAP)
            .paint(roles.ink_label)
            .tracking(self.tracking * 1.5)
            .align(Align::Center, VAlign::Baseline);
        let value = TextStyle::new(self.faces.digits, g::TILE_VALUE_CAP)
            .paint(roles.ink)
            .align(Align::Center, VAlign::Baseline)
            .tabular();
        for k in 0..3 {
            let y = g::TILE_Y0 + g::TILE_PITCH * k as f32;
            p.text(vec2(g::TIL.x, y), self.tiles.labels[k].as_str(), &label);
            p.text(
                vec2(g::TIL.x, y + g::TILE_VALUE_DY),
                self.tiles.values[k].as_str(),
                &value,
            );
            if k > 0 {
                p.fill(
                    &Shape::line(
                        vec2(g::TIL.x - g::TILE_RULE_HALF, y - 22.0),
                        vec2(g::TIL.x + g::TILE_RULE_HALF, y - 22.0),
                        1.5,
                    ),
                    c8(TILE_RULE),
                );
            }
        }
    }

    fn draw_tyres(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let digits = TextStyle::new(self.faces.digits, g::TYRE_CAP)
            .paint(roles.ink)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        for (w, c) in g::TYRES.into_iter().enumerate() {
            p.fill(&Shape::circle(c, g::TYRE_R), roles.oled_black);
            let slip = self.tyre_slip[w];
            let (rim, width) = if slip > SLIP_LIMIT {
                (roles.warning, 3.0)
            } else if slip > SLIP_OUTLINE {
                (roles.ink, 3.0)
            } else if self.tyre_hot[w] {
                (pal.primary, 2.0)
            } else {
                (c8(TYRE_RIM), 2.0)
            };
            p.stroke(&Shape::circle(c, g::TYRE_R), rim, Stroke::new(width));
            if self.tyres_sent {
                let mut s: StackStr<8> = StackStr::new();
                let _ = write!(s, "{}", self.tyre_shown[w]);
                p.text(c, s.as_str(), &digits);
            }
        }
    }

    fn draw_lamps(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        const NAMES: [&str; 4] = ["SPIN", "FUEL", "LIM", "LOCK"];
        let model = TextStyle::new(self.faces.label, g::MODEL_CAP)
            .paint(c8(MODEL_INK))
            .tracking(self.tracking * 2.0)
            .align(Align::Center, VAlign::CapMiddle);
        for (i, (c, name)) in g::LAMPS.into_iter().zip(NAMES).enumerate() {
            let on = self.lamps[i];
            let col = match i {
                1 => roles.warning,
                2 => pal.shift_lamp(),
                _ => pal.primary,
            };
            let shape = Shape::pill(Rect::from_center_size(c, g::LAMP));
            p.fill(&shape, if on { col } else { c8(LAMP_OFF) });
            let ink = TextStyle::new(self.faces.label, g::LAMP_CAP)
                .paint(if on { roles.oled_black } else { c8(LAMP_OFF_INK) })
                .tracking(self.tracking * 2.0)
                .align(Align::Center, VAlign::CapMiddle);
            p.text(c, name, &ink);
            if i == 0 || i == 3 {
                p.text(c + vec2(0.0, g::MODEL_DY), "MODEL", &model);
            }
        }
    }

    /// The left pad's performance line and the right pad's logo zone.
    fn draw_pads(&self, p: &mut Painter<'_>, pal: &Palette) {
        let text = TextStyle::new(self.faces.label, g::PLATE_CAP)
            .paint(c8(PLATE_INK))
            .tracking(self.tracking * 1.5)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(g::PLATE_TEXT, self.plate_text.as_str(), &text);
        logo_zone(p, g::LOGO, &self.logo, self.faces.wide, LogoVariant::Full, pal);
    }
}

/// A flat-sided hexagon (vertices left and right) round `c` with circumradius `r`.
fn hexagon(c: Vec2, r: f32) -> [Vec2; 6] {
    let mut out = [Vec2::ZERO; 6];
    for (k, o) in out.iter_mut().enumerate() {
        *o = c + pol(r, 60.0 * k as f32);
    }
    out
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(BionicSpaceframe::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_spiral_families_cross_at_right_angles() {
        // r = r0 e^(±θ): the tangent makes 45° with the radius, so the families cross at 90°.
        for k in 1..8 {
            let t = core::f32::consts::PI / 8.0 * k as f32 / 8.0;
            for sg in [1.0_f32, -1.0] {
                let a = spiral_point(0, sg, t);
                let b = spiral_point(0, sg, t + 1e-3);
                let tangent = (b - a).normalize_or_zero();
                let radial = a.normalize_or_zero();
                let ang = tangent.dot(radial).clamp(-1.0, 1.0).acos().to_degrees();
                assert!((ang - 45.0).abs() < 0.2, "{ang}");
            }
        }
    }

    #[test]
    fn the_glint_paths_end_at_the_mounts_and_cross_the_rear_tyre_nodes() {
        let l = GlintPath::new(4, 1.0, g::PADS[0]);
        let r = GlintPath::new(0, -1.0, g::PADS[1]);
        assert!((l.pts[GLINT_N - 1] - g::PADS[0]).length() < 1e-3);
        assert!((r.pts[GLINT_N - 1] - g::PADS[1]).length() < 1e-3);
        let node = |path: &GlintPath, c: Vec2| path.pts.iter().any(|p| (*p - c).length() < 1.0);
        assert!(node(&l, g::TYRES[2]) && node(&r, g::TYRES[3]));
        assert!((l.length() - r.length()).abs() < 1e-2, "mirror paths");
    }

    #[test]
    fn a_glint_runs_its_path_and_ends() {
        let len = GlintPath::new(4, 1.0, g::PADS[0]).length();
        let mut gl = Glint::default();
        gl.start(true);
        assert_eq!(gl.head(len), Some(0.0));
        let mut frames = 0;
        while gl.age.is_some() && frames < 1000 {
            gl.update(1.0 / 120.0, len);
            frames += 1;
        }
        let secs = frames as f32 / 120.0;
        assert!(secs > len / GLINT_SPEED && secs < 0.5, "{secs}");
        gl.start(false);
        assert_eq!(gl.head(len), Some(len), "a downshift runs inward from the mount");
    }

    #[test]
    fn the_strobe_and_the_windows_stay_under_the_flash_limit() {
        // RL13: the one strobing part is at most 42 px on its longest side.
        assert!(2.0 * g::STROBE_GLOW_R <= 42.0);
        for i in 0..WINDOWS {
            let w = window_outline(i);
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for p in w {
                lo = lo.min(p.y);
                hi = hi.max(p.y);
            }
            assert!(hi - lo <= 42.0, "window {i} {}", hi - lo);
        }
    }

    #[test]
    fn the_layout_stays_inside_the_envelope() {
        let env = Rect::from_points(vec2(-720.0, -320.0), vec2(720.0, 240.0));
        let inside = |p: Vec2| env.contains(p);
        for i in 0..WINDOWS {
            assert!(window_outline(i).iter().all(|p| inside(*p)));
        }
        for c in g::TYRES {
            assert!(inside(c - vec2(g::TYRE_R, g::TYRE_R)) && inside(c + vec2(g::TYRE_R, g::TYRE_R)));
        }
        for c in g::LAMPS {
            assert!(inside(c - g::LAMP * 0.5) && inside(c + g::LAMP * 0.5 + vec2(0.0, g::MODEL_DY)));
        }
        assert!(inside(g::LOGO.min) && inside(g::LOGO.max));
        assert!(hexagon(g::GEAR, g::HEX_OUTER).iter().all(|p| inside(*p)));
    }

    #[test]
    fn the_performance_line_falls_back_to_the_drivetrain() {
        assert_eq!(plate_text(900, 2).as_str(), "PI 900 \u{b7} AWD");
        assert_eq!(plate_text(0, 1).as_str(), "RWD", "no index");
        assert_eq!(plate_text(1200, 0).as_str(), "FWD", "index out of range");
        assert_eq!(plate_text(-5, 7).as_str(), "", "neither known");
        assert_eq!(plate_text(512, 9).as_str(), "PI 512");
    }

    #[test]
    fn tyre_temperatures_are_read_as_fahrenheit() {
        assert!((tyre_c(212.0) - 100.0).abs() < 1e-3);
        assert_eq!(tyre_c(f32::NAN), (0.0 - 32.0) * (5.0 / 9.0));
    }
}
