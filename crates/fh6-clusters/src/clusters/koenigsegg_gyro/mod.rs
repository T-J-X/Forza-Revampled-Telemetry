//! Koenigsegg Gyro (`ClusterTheme::KoenigseggGyro`), catalog row 11: Hypercar, Classic Analog,
//! cockpit. The Jesko SmartCluster (`RESEARCH.md`, board v3 R0 PASS 2026-12-15): a polished frame
//! that turns with the wheel round a screen whose round core stays level, and the Jesko's pendulum
//! G-meter beside it. The frame and the G-meter housing are Blender renders
//! (`assets/clusters/koenigsegg_gyro/`, recipe `tools/asset-forge/src/recipes/koenigsegg_gyro.rs`);
//! everything on the glass is drawn live.
//!
//! Zone table (local 4K px round the cockpit anchor (1920, 1835), y down; `geom`):
//!
//! | Zone | Element | Place | Rank |
//! |---|---|---|---|
//! | Frame | black-chrome frame sprite and screen, turning steer x 0.1, clamped to ±4° | centre (0, −23), screen 660 × 396 | 5 |
//! | Gear | level numeral at 12 | cap 84, cap middle (0, −164) | 1 |
//! | Rev ring | two rows of 10 cells a side filling up to the gear | radius 0.82..0.94 of 182 | 3 |
//! | Rev band | rpm and the two indicator arrows (the shift strip) | 340 × 55 at (0, −23) | 1 |
//! | Speed | tabular speed and unit under the band | (0, +132) | 2 |
//! | POWER · BOOST | two cell fans on the lower arc | 0.66..0.94 | 4 |
//! | Corners | throttle, brake, lateral G, longitudinal G scales | screen corners, turn with the frame | 4 |
//! | Logo | the car's logo or the custom name | 64 × 64 at (−32, +7) | 5 |
//! | G-meter | level housing and pendulum | (−488, −23), r 88 | 4 |
//!
//! Signature moments: the frame turns while the core holds level (the Jesko's gyroscope); at the
//! shift point both lime arrows stand solid and the cue under the gear lights; only on the limiter
//! do the arrows strobe (10 Hz, lit first) while the band's lime rim breathes (2 Hz). Reduced flash
//! gives both the 2 Hz breath. Colours: the dash's own tokens (`koenigseggGyro`) while the palette
//! is factory or family; Custom and Random override them.
//!
//! Honesty: tyre temperature, fuel and oil are not in the verified telemetry, so the real screen's
//! coolant, oil and fuel corners carry throttle, brake and the two G axes, and the trip pair is
//! distance integrated from the verified speed (since the dash started, and since the last stop).
use fh6_kit::cluster::Setup;
use fh6_kit::{
    vec2, Align, BlendMode, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gear, Hysteresis, ImageId, ImagePaint,
    Layout, Logo, Painter, Palette, PaletteSource, PowerUnit, Rect, Shape, Signals, Spring, SpringSpec, Strobe, Stroke,
    TextStyle, Tokens, VAlign, Vec2, MIN_LIMITER_RPM,
};

use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::VirtualLight;

/// The token family holding this dash's own colours (`data/design_tokens.json`).
const PALETTE_KEY: &str = "koenigseggGyro";

/// Board v3's layout in local px round the cockpit anchor (`gen3.mjs`).
mod geom {
    use fh6_kit::{vec2, Rect, Vec2};

    /// The cluster centre: the frame's pivot.
    pub const C: Vec2 = Vec2 { x: 0.0, y: -23.0 };
    /// Screen (5:3) and corner radius.
    pub const W: f32 = 660.0;
    pub const H: f32 = 0.6 * W;
    pub const SR: f32 = 0.03 * W;
    /// The lime circle's radius.
    pub const CR: f32 = 0.46 * H;
    /// The frame sprite's side (the recipe's `frame_size`).
    pub const FRAME_SIDE: f32 = 930.7;
    /// The G-meter.
    pub const GC: Vec2 = Vec2 { x: -488.0, y: -23.0 };
    pub const GR: f32 = 88.0;
    /// The rpm band.
    pub const BAND_W: f32 = 0.93 * CR * 2.0;
    pub const BAND_H: f32 = 0.14 * H;
    /// Frame tilt per steer unit (degrees) and its clamp (variant A, orch-hypercar 2026-12-16).
    pub const TILT_PER_STEER: f32 = 0.1;
    pub const TILT_MAX: f32 = 4.0;
    /// The carbon-twill hub under the post, round the pivot (the recipe's `g::HUB_*`): its arc's
    /// top, the chord where the envelope cuts it, and half that chord.
    pub const HUB_TOP: f32 = H * 0.5 + 8.0;
    pub const HUB_BOT: f32 = 248.0;
    pub const HUB_HALF: f32 = 140.0;
    /// The cockpit envelope in local px.
    pub const ENVELOPE: [f32; 4] = [-720.0, -320.0, 1440.0, 560.0];

    /// The screen's rect, unturned.
    pub fn screen() -> Rect {
        Rect::from_xywh(C.x - W * 0.5, C.y - H * 0.5, W, H)
    }

    /// The envelope as a rect (the plate's frame).
    pub fn plate() -> Rect {
        let [x, y, w, h] = ENVELOPE;
        Rect::from_xywh(x, y, w, h)
    }

    /// Fits the envelope into `target`: 1 and no offset when it is the cockpit one, else the
    /// largest scale (≤ 1) that fits, centred.
    pub fn fit(target: Rect) -> (f32, Vec2) {
        let band = plate();
        let k = (target.width() / band.width())
            .min(target.height() / band.height())
            .min(1.0);
        if !(k.is_finite() && k > 0.0) {
            return (1.0, Vec2::ZERO);
        }
        if k >= 0.999 {
            (1.0, Vec2::ZERO)
        } else {
            (k, target.center() - band.center() * k)
        }
    }

    /// A point at `r` and `deg` (0 at 12, clockwise) round `c`.
    pub fn polar(c: Vec2, r: f32, deg: f32) -> Vec2 {
        let a = deg.to_radians();
        c + vec2(r * a.sin(), -r * a.cos())
    }
}

use geom::{polar, C, CR, H, W};

/// Cells on each side of the rev ring.
const SIDE_CELLS: usize = 10;
/// The arrows fill over this share of the shift point (board v3: the last 8%).
const ARROW_FROM: f32 = 0.92;
/// Power and boost fan cells.
const FAN_CELLS: usize = 7;
/// Boost's smallest full scale (bar) and psi per bar.
const BOOST_FLOOR_BAR: f32 = 1.0;
const PSI_PER_BAR: f32 = 14.503_77;
/// Boost below this share of a psi over the run is a naturally aspirated car.
const BOOSTED_PSI: f32 = 1.0;
/// Power's smallest full scale (W), so the first frames do not fill the fan.
const POWER_FLOOR_W: f32 = 100_000.0;
/// The last rpm digit holds within this (rpm).
const RPM_HOLD: f32 = 60.0;
/// G scale full (g) and the pendulum's clamp (degrees).
const G_FULL: f32 = 2.0;
const PHI_MAX: f32 = 70.0;
/// A gap in updates at least this long (s) ends in a snapped frame.
const RESUME_DT: f32 = 0.09;
/// The frame spring: critically damped at 12 rad/s.
const FRAME_SPRING: SpringSpec = SpringSpec {
    period: core::f32::consts::TAU / 12.0,
    zeta: 1.0,
};
/// The pendulum's spring: a little lively, as the real one.
const PENDULUM_SPRING: SpringSpec = SpringSpec { period: 0.5, zeta: 0.6 };
/// Strobe lead, so its first frame reads lit.
const STROBE_LEAD: f32 = 1e-4;
/// Relative light of the static print and of the unlit parts (linear; static cap 0.20).
const STATIC_LIME: f32 = 0.27;
const UNLIT_ARROW: f32 = 0.04;
const UNLIT_CELL: f32 = 0.65;
const UNLIT_FAN: f32 = 0.6;
const GROUND: f32 = 0.02;

/// The rev device: the screen's own segment ring and indicator arrows.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Revs {
    /// Cells lit on each side (0..=10).
    lit: usize,
    /// The first red-zone (lime) cell index, from the bottom.
    zone_from: usize,
    /// The arrows' fill from the tail (0..1).
    arrows: f32,
    /// At the shift point: arrows solid, the gear's cue lit.
    shift: bool,
    /// On the limiter.
    limiter: bool,
    /// Seconds on the limiter, wrapped at 1 s.
    since: Option<f32>,
}

impl Revs {
    /// Advances one frame on the shared rev signals (`REV-LIMITER-SPEC.md`): the shift state
    /// releases `hyst` rpm under the shift point; a car with no shift cue shows none (RL17).
    fn update(&mut self, sig: &Signals, hyst: f32, dt: f32, fresh: bool) {
        let max = finite(sig.limiter_rpm);
        let known = max >= MIN_LIMITER_RPM;
        let rpm = finite(sig.rpm).max(0.0);
        let shift = finite(sig.shift_rpm);
        let cue = known && !sig.no_shift_cue && shift > 0.0;
        let h = if fresh { 0.0 } else { finite(hyst).max(0.0) };
        self.limiter = known && sig.on_limiter;
        self.shift = cue && (self.limiter || rpm >= if self.shift { shift - h } else { shift });
        let share = if known { (rpm / max).clamp(0.0, 1.0) } else { 0.0 };
        self.lit = if self.limiter {
            SIDE_CELLS
        } else {
            (share * SIDE_CELLS as f32).round() as usize
        };
        self.zone_from = if cue {
            (((shift / max).clamp(0.0, 1.0) * SIDE_CELLS as f32) as usize).min(SIDE_CELLS - 1)
        } else {
            SIDE_CELLS
        };
        self.arrows = if self.shift {
            1.0
        } else if cue {
            ((rpm / shift - ARROW_FROM) / (1.0 - ARROW_FROM)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.since = match (self.limiter, self.since) {
            (false, _) => None,
            (true, None) => Some(0.0),
            (true, Some(t)) => Some((t + finite(dt).max(0.0)).rem_euclid(1.0)),
        };
    }

    /// The arrows' light this frame: the 10 Hz strobe on the limiter (the 2 Hz breath with
    /// reduced flash), else 1.
    fn arrow_level(&self, calm: bool) -> f32 {
        match self.since {
            None => 1.0,
            Some(t) if calm => Strobe::breath(t + STROBE_LEAD),
            Some(t) => {
                if Strobe::LIMITER.on(t + STROBE_LEAD) {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }

    /// The band rim's light on the limiter: a 2 Hz breath in both modes (it is 55 px tall, over
    /// the 42 px a 10 Hz part may be, RL13).
    fn rim_level(&self) -> Option<f32> {
        self.since.map(|t| Strobe::breath(t + STROBE_LEAD))
    }
}

/// The level readouts and needles' state.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Readout {
    rpm: Hysteresis,
    rpm_shown: i64,
    speed: Hysteresis,
    speed_shown: i64,
    /// Power as a share of the most seen; boost likewise (`None` until the car boosts).
    peak_w: f32,
    power: f32,
    peak_bar: f32,
    boost: Option<f32>,
    /// Metres since the dash started and since the last stop.
    trip_m: f32,
    stint_m: f32,
}

impl Default for Readout {
    fn default() -> Self {
        Self {
            rpm: Hysteresis::new(0.0, RPM_HOLD),
            rpm_shown: 0,
            speed: Hysteresis::new(0.0, 0.6),
            speed_shown: 0,
            peak_w: POWER_FLOOR_W,
            power: 0.0,
            peak_bar: BOOST_FLOOR_BAR,
            boost: None,
            trip_m: 0.0,
            stint_m: 0.0,
        }
    }
}

impl Readout {
    fn update(&mut self, sig: &Signals, watts: f32, psi: f32, dt: f32) {
        // On the limiter the rpm bounces off the cut every frame: the digits hold, so only the
        // arrows strobe (DGM, flash isolation).
        let limiter = sig.on_limiter && finite(sig.limiter_rpm) >= MIN_LIMITER_RPM;
        if !limiter || self.rpm_shown == 0 {
            self.rpm_shown = self.rpm.update(finite(sig.rpm).clamp(0.0, 99_999.0));
        }
        self.speed_shown = self.speed.update(finite(sig.speed).clamp(0.0, 999.0));
        let watts = finite(watts).max(0.0);
        self.peak_w = self.peak_w.max(watts);
        self.power = (watts / self.peak_w).clamp(0.0, 1.0);
        let psi = finite(psi);
        if psi >= BOOSTED_PSI {
            self.peak_bar = self.peak_bar.max(psi / PSI_PER_BAR);
            self.boost.get_or_insert(0.0);
        }
        if let Some(b) = self.boost.as_mut() {
            *b = (psi.max(0.0) / PSI_PER_BAR / self.peak_bar).clamp(0.0, 1.0);
        }
        let v = finite(sig.speed_ms).abs();
        let step = v * finite(dt).clamp(0.0, 0.1);
        self.trip_m += step;
        if v < 0.5 {
            self.stint_m = 0.0;
        } else {
            self.stint_m += step;
        }
    }

    /// The distance readout in the display unit (km or miles).
    fn distance(sig: &Signals, metres: f32) -> i64 {
        let per = match sig.unit {
            fh6_kit::SpeedUnit::Kmh => 1000.0,
            fh6_kit::SpeedUnit::Mph => 1609.344,
        };
        ((metres / per) as i64).clamp(0, 999)
    }
}

/// The frame sprite and the G-meter plate at the light's three keys.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Art {
    plate: [Option<ImageId>; 3],
    frame: [Option<ImageId>; 3],
}

/// The key azimuths' swing (degrees) round the rest key (the recipe's renders).
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;

impl Art {
    fn load(setup: &mut Setup<'_>) -> Self {
        let mut art = Self::default();
        for k in 0..3 {
            art.plate[k] = load(setup, &format!("plate_cockpit_k{k}.png"));
            art.frame[k] = load(setup, &format!("frame_k{k}.png"));
        }
        art
    }

    /// Cross-fades the three keys over `rect` with the light's azimuth; false without the rest key.
    fn blend(p: &mut Painter<'_>, set: &[Option<ImageId>; 3], rect: Rect, weights: [f32; 2]) -> bool {
        let Some(base) = set[0] else {
            return false;
        };
        let swing = (weights[0] + weights[1]).min(1.0);
        if swing < 1.0 {
            p.scoped(|p| {
                p.set_opacity(1.0 - swing);
                p.fill(&Shape::rect(rect), ImagePaint::new(base, rect));
            });
        }
        for (image, weight) in set.iter().skip(1).zip(weights) {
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
}

fn load(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters/koenigsegg_gyro").join(name);
    if !path.is_file() {
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            tracing::warn!(asset = %path.display(), %error, "a KoenigseggGyro asset did not load");
            None
        }
    }
}

/// The weights of the two swing keys (−25°, +25°) for the light's `angle` (radians).
fn swing_weights(angle: f32) -> [f32; 2] {
    let d = (angle.to_degrees() - REST_DEG) / SWING_DEG;
    if !d.is_finite() {
        return [0.0, 0.0];
    }
    let d = d.clamp(-1.0, 1.0);
    [(-d).max(0.0), d.max(0.0)]
}

/// The frame tilt (radians) the raw steer asks for.
fn tilt_target(steer: i8) -> f32 {
    (f32::from(steer) * geom::TILT_PER_STEER)
        .clamp(-geom::TILT_MAX, geom::TILT_MAX)
        .to_radians()
}

/// The pendulum's angle (radians) under `g_lat`: it hangs along the felt force (RESEARCH 4.3).
fn pendulum_target(g_lat: f32) -> f32 {
    (-finite(g_lat).atan2(1.0)).clamp(-PHI_MAX.to_radians(), PHI_MAX.to_radians())
}

/// The faces, resolved once in `new()`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    digits: FontId,
    label: FontId,
    wide: FontId,
}

/// The Koenigsegg Gyro cluster.
#[derive(Debug, Clone)]
pub struct KoenigseggGyro {
    faces: Faces,
    own: Faces,
    role_display: FontId,
    seen_display: FontId,
    art: Art,
    own_palette: Palette,
    palette: Palette,
    sig: Signals,
    logo: Logo,
    calm: bool,
    fresh: bool,
    revs: Revs,
    hyst: f32,
    out: Readout,
    gear: HeroGear,
    tilt: Spring,
    tilt_to: f32,
    pendulum: Spring,
    pendulum_to: f32,
    light: VirtualLight,
    throttle: f32,
    brake: f32,
}

impl KoenigseggGyro {
    /// Builds the cluster: faces, springs and the rendered hardware (procedural without it).
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let art = Art::load(setup);
        let t: &Tokens = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let wide = setup.fonts.role(FontRole::Wide);
        let faces = Faces {
            digits: setup.fonts.find("Russo One", 400, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            wide,
        };
        let own_palette = Palette::family(t, PALETTE_KEY);
        Self {
            faces,
            own: faces,
            role_display: display,
            seen_display: display,
            art,
            own_palette,
            palette: own_palette,
            sig: Signals::default(),
            logo: Logo::default(),
            calm: false,
            fresh: true,
            revs: Revs::default(),
            hyst: t.rev_stages.hysteresis_rpm,
            out: Readout::default(),
            gear: HeroGear::new(t),
            tilt: Spring::new(FRAME_SPRING, 0.0),
            tilt_to: 0.0,
            pendulum: Spring::new(PENDULUM_SPRING, 0.0),
            pendulum_to: 0.0,
            light: VirtualLight::new(t),
            throttle: 0.0,
            brake: 0.0,
        }
    }
}

impl Cluster for KoenigseggGyro {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let sig = *input.signals;
        self.sig = sig;
        self.palette = match input.palette.source {
            PaletteSource::Factory | PaletteSource::Family => self.own_palette,
            PaletteSource::Custom | PaletteSource::Random(_) => *input.palette,
        };
        self.calm = input.reduced_flash;
        let display = input.fonts.display;
        if display != self.seen_display {
            self.seen_display = display;
            self.faces = if display == self.role_display {
                self.own
            } else {
                Faces {
                    digits: display,
                    ..self.own
                }
            };
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
        let fresh = self.fresh || dt >= RESUME_DT;
        self.fresh = false;

        self.revs.update(&sig, self.hyst, dt, fresh);
        self.out
            .update(&sig, input.telemetry.power_watts, input.telemetry.boost_psi, dt);
        if fresh {
            self.gear.snap(sig.gear);
        }
        self.gear.update(sig.gear, 0.0, dt);
        self.throttle = finite(sig.throttle).clamp(0.0, 1.0);
        self.brake = finite(sig.brake).clamp(0.0, 1.0);

        self.tilt_to = tilt_target(input.telemetry.steer);
        self.pendulum_to = pendulum_target(sig.g_lat);
        if fresh {
            self.tilt.reset(self.tilt_to);
            self.pendulum.reset(self.pendulum_to);
        } else {
            self.tilt.update(self.tilt_to, dt);
            self.pendulum.update(self.pendulum_to, dt);
        }
        self.light.update(sig.g_lat, dt);
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        let pal = self.palette;
        let (k, off) = geom::fit(layout.envelope);
        p.scoped(|p| {
            p.translate(off);
            p.scale(k);
            let weights = swing_weights(self.light.angle());
            if !Art::blend(p, &self.art.plate, geom::plate(), weights) {
                fallback_plate(p, &pal);
            }
            self.draw_gmeter(p, &pal);
            // Everything that turns with the wheel.
            p.scoped(|p| {
                p.rotate_about(finite(self.tilt.value()), C);
                let side = Rect::from_center_size(C, Vec2::splat(geom::FRAME_SIDE));
                if !Art::blend(p, &self.art.frame, side, weights) {
                    fallback_frame(p, &pal);
                }
                self.draw_screen(p, &pal);
                self.draw_corners(p, &pal);
            });
            // The level core.
            self.draw_core(p, &pal);
        });
    }

    fn animating(&self) -> bool {
        self.revs.limiter
            || self.gear.animating()
            || !self.tilt.settled(self.tilt_to, 1e-4)
            || !self.pendulum.settled(self.pendulum_to, 1e-4)
    }
}

/// A small label style at cap `cap`.
fn label(face: FontId, cap: f32, color: Color) -> TextStyle {
    TextStyle::new(face, cap)
        .paint(color)
        .align(Align::Center, VAlign::CapMiddle)
}

/// Draws the cells of an annular arc from `a0` to `a1` degrees, `n` of them, coloured by `color`.
#[allow(clippy::too_many_arguments)]
fn cells(
    p: &mut Painter<'_>,
    r0: f32,
    r1: f32,
    a0: f32,
    a1: f32,
    n: usize,
    gap: f32,
    mut color: impl FnMut(usize) -> Color,
) {
    let step = (a1 - a0) / n as f32;
    let (mid, width) = ((r0 + r1) * 0.5, (r1 - r0).max(1.0));
    for i in 0..n {
        let b0 = a0 + i as f32 * step + gap * 0.5;
        let sweep = (step - gap).max(0.1);
        p.fill(
            &Shape::arc(C, mid, width, (b0 - 90.0).to_radians(), sweep.to_radians(), Cap::Butt),
            color(i),
        );
    }
}

/// The digits of `v` (0..=99999) zero-padded to at least `min` cells, in `buf`.
fn padded(v: i64, min: usize, buf: &mut [u8; 5]) -> &str {
    let mut v = v.clamp(0, 99_999);
    let mut i = buf.len();
    while i > 0 && (v > 0 || buf.len() - i < min.max(1)) {
        i -= 1;
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
    }
    core::str::from_utf8(&buf[i..]).unwrap_or("0")
}

impl KoenigseggGyro {
    /// The screen's near-black ground, its side pointers and rules, and the 12 o'clock stripe.
    fn draw_screen(&self, p: &mut Painter<'_>, pal: &Palette) {
        let screen = geom::screen();
        p.fill(&Shape::round_rect(screen, geom::SR), pal.primary.intensity(GROUND));
        let rule = pal.accent.intensity(STATIC_LIME);
        for side in [-1.0_f32, 1.0] {
            let tip = C + vec2(side * CR, 0.0);
            let pts = [
                tip - vec2(side * 0.03 * W, 0.0),
                tip + vec2(0.0, -0.016 * W),
                tip + vec2(side * 0.03 * W, 0.0),
                tip + vec2(0.0, 0.016 * W),
            ];
            p.fill(&Shape::Polygon { points: &pts }, pal.primary.intensity(UNLIT_CELL));
            for dy in [-4.0, 4.0] {
                p.fill(
                    &Shape::line(
                        tip + vec2(side * 0.03 * W, dy),
                        vec2(C.x + side * W * 0.5, C.y + dy),
                        2.0,
                    ),
                    rule,
                );
            }
        }
        let top = C.y - H * 0.5 - 0.09 * W;
        p.fill(
            &Shape::round_rect(Rect::from_xywh(C.x - 14.0, top + 1.5, 28.0, 6.0), 2.0),
            pal.roles.ink.intensity(0.2),
        );
    }

    /// The four corner scales: throttle, brake, lateral and longitudinal G, eight cells with one
    /// lit, each with its own tag in a ring.
    fn draw_corners(&self, p: &mut Painter<'_>, pal: &Palette) {
        let lime = pal.accent.intensity(STATIC_LIME);
        let lat = (finite(self.sig.g_lat).abs() / G_FULL).clamp(0.0, 1.0);
        let lon = (finite(self.sig.g_long).abs() / G_FULL).clamp(0.0, 1.0);
        // (first cell angle, last, icon offset, tag, value, lit from the high end)
        let corners = [
            (-70.0, -42.0, [-0.41, -0.37], "THR", self.throttle, false, ["0", "100"]),
            (42.0, 70.0, [0.41, -0.37], "BRK", self.brake, true, ["100", "0"]),
            (-132.0, -104.0, [-0.41, 0.37], "LAT", lat, false, ["0", "2"]),
            (104.0, 132.0, [0.41, 0.37], "LON", lon, true, ["0", "2"]),
        ];
        for (a0, a1, at, tag, v, reverse, ends) in corners {
            let idx = (v * 7.0).round() as usize;
            cells(p, CR * 1.10, CR * 1.27, a0, a1, 8, 1.8, |c| {
                let from_low = if reverse { 7 - c } else { c };
                if from_low == idx {
                    pal.roles.ink
                } else {
                    pal.primary.intensity(UNLIT_CELL)
                }
            });
            let icon = C + vec2(at[0] * W, at[1] * H);
            p.stroke(&Shape::circle(icon, 0.045 * W), lime, Stroke::rim_px(2.6));
            p.text(icon, tag, &label(self.faces.label, 14.0, lime));
            // The scale ends, just outside the cell arc: the high end lime, as on the board.
            let angles = [a0 - 8.0, a1 + 8.0];
            for (text, ang) in ends.into_iter().zip(angles) {
                let at = polar(C, CR * 1.2, ang);
                let color = if text == "0" {
                    pal.roles.ink.intensity(STATIC_LIME)
                } else {
                    lime
                };
                p.text(at, text, &label(self.faces.label, 13.0, color));
            }
        }
    }

    /// The level core: rings, rev cells, fans, gear, band, arrows, trip, speed and logo.
    fn draw_core(&self, p: &mut Painter<'_>, pal: &Palette) {
        let lime = pal.accent.intensity(STATIC_LIME);
        for (a0, sweep) in [(8.0_f32, 164.0_f32), (188.0, 164.0)] {
            p.fill(
                &Shape::arc(
                    C,
                    CR,
                    0.0055 * W,
                    (a0 - 90.0).to_radians(),
                    sweep.to_radians(),
                    Cap::Butt,
                ),
                lime,
            );
        }
        p.stroke(
            &Shape::circle(C, CR * 0.975),
            pal.roles.ink.intensity(0.1),
            Stroke::rim_px(1.4),
        );
        self.draw_revs(p, pal);
        self.draw_fans(p, pal);
        self.draw_gear(p, pal);
        self.draw_band(p, pal);
        self.draw_speed(p, pal);
        let logo = Rect::from_xywh(C.x - 32.0, C.y + 30.0, 64.0, 64.0);
        logo_zone(p, logo, &self.logo, self.faces.wide, LogoVariant::Full, pal);
    }

    /// Both sides fill from the bottom up to the gear (RL20); the cells past the shift point
    /// are lime.
    fn draw_revs(&self, p: &mut Painter<'_>, pal: &Palette) {
        let r = self.revs;
        let color = |from_bottom: usize| {
            if from_bottom >= r.lit {
                pal.primary.intensity(UNLIT_CELL)
            } else if from_bottom >= r.zone_from {
                pal.accent
            } else {
                pal.roles.ink
            }
        };
        cells(p, CR * 0.82, CR * 0.94, -80.0, -22.0, SIDE_CELLS, 1.6, color);
        cells(p, CR * 0.82, CR * 0.94, 22.0, 80.0, SIDE_CELLS, 1.6, |i| {
            color(SIDE_CELLS - 1 - i)
        });
    }

    /// POWER (left) and BOOST (right), two rows deep, filling from the bottom.
    fn draw_fans(&self, p: &mut Painter<'_>, pal: &Palette) {
        let power_unit = match self.sig.power_unit {
            PowerUnit::Hp => "hp",
            PowerUnit::Kw => "kW",
        };
        let fans = [
            (-1.0_f32, Some(self.out.power), "POWER", power_unit),
            (1.0, self.out.boost, "BOOST", "bar"),
        ];
        for (side, value, name, unit) in fans {
            let Some(v) = value else { continue };
            let lit = (v * FAN_CELLS as f32).round() as usize;
            let (a0, a1) = if side < 0.0 { (-140.0, -104.0) } else { (104.0, 140.0) };
            for (r0, r1) in [(0.82, 0.94), (0.66, 0.78)] {
                cells(p, CR * r0, CR * r1, a0, a1, FAN_CELLS, 1.5, |i| {
                    let from_bottom = if side < 0.0 { i } else { FAN_CELLS - 1 - i };
                    if from_bottom < lit {
                        pal.roles.ink
                    } else {
                        pal.primary.intensity(UNLIT_FAN)
                    }
                });
            }
            let x = C.x + side * 62.0;
            p.text(
                vec2(x, C.y + 53.0),
                name,
                &label(self.faces.label, 11.0, pal.roles.ink.intensity(0.8)),
            );
            p.text(
                vec2(x, C.y + 71.0),
                unit,
                &label(self.faces.label, 11.0, lime_text(pal)),
            );
        }
    }

    /// The gear at 12 and, at the shift point, the lit cue under it.
    fn draw_gear(&self, p: &mut Painter<'_>, pal: &Palette) {
        let text = self.gear.gear().label();
        let color = match self.gear.gear() {
            Gear::Neutral => pal.roles.ink.intensity(0.72),
            _ => self.gear.color(pal),
        };
        let (dy, scale) = self.gear.entry();
        let center = C + vec2(0.0, -141.0 + dy);
        p.layer(fh6_kit::LayerOptions::bloom(), |p| {
            p.scoped(|p| {
                p.translate(center);
                p.scale(scale);
                p.text(Vec2::ZERO, text, &label(self.faces.digits, 82.0, color));
            });
        });
        let cue = if self.revs.shift {
            pal.accent
        } else {
            pal.accent.intensity(UNLIT_ARROW)
        };
        let t = C + vec2(0.0, -48.0);
        p.stroke(&Shape::circle(t, 13.0), cue, Stroke::rim_px(2.4));
        let chevron = [t + vec2(-6.0, 3.0), t + vec2(0.0, -4.0), t + vec2(6.0, 3.0)];
        p.fill(
            &Shape::Polyline {
                points: &chevron,
                width: 2.6,
                closed: false,
            },
            cue,
        );
    }

    /// The rpm band with the two indicator arrows that are the shift strip.
    fn draw_band(&self, p: &mut Painter<'_>, pal: &Palette) {
        let band = Rect::from_center_size(C, vec2(geom::BAND_W, geom::BAND_H));
        let shape = Shape::round_rect(band, geom::BAND_H * 0.5);
        p.fill(&shape, pal.secondary);
        if let Some(level) = self.revs.rim_level() {
            p.stroke(&shape, pal.accent.intensity(level), Stroke::rim_px(3.0));
        }
        let mut buf = [0u8; 5];
        let rpm = padded(self.out.rpm_shown, 4, &mut buf);
        let digits = TextStyle::new(self.faces.digits, 36.0)
            .paint(pal.roles.ink)
            .tabular()
            .align(Align::Center, VAlign::CapMiddle);
        p.text(C + vec2(-18.0, 1.0), rpm, &digits);
        p.text(
            C + vec2(84.0, 1.0),
            "rpm",
            &label(self.faces.label, 13.0, pal.roles.ink),
        );
        self.draw_arrows(p, pal);
    }

    /// Each arrow fills from its tail to its tip; lit ones strobe only on the limiter.
    fn draw_arrows(&self, p: &mut Painter<'_>, pal: &Palette) {
        // 40 px long so the arrow with its edge AA stays within RL's 42 px strobe limit.
        let (ah, al, tail, head) = (32.0_f32, 40.0_f32, 13.0_f32, 18.0_f32);
        let fill = finite(self.revs.arrows).clamp(0.0, 1.0);
        let level = self.revs.arrow_level(self.calm);
        for side in [-1.0_f32, 1.0] {
            let tip = C.x + side * (geom::BAND_W * 0.5 - 10.0);
            let back = tip - side * al;
            let neck = tip - side * head;
            let y = C.y;
            let pts = [
                vec2(tip, y),
                vec2(neck, y - ah * 0.5),
                vec2(neck, y - tail * 0.5),
                vec2(back, y - tail * 0.5),
                vec2(back, y + tail * 0.5),
                vec2(neck, y + tail * 0.5),
                vec2(neck, y + ah * 0.5),
            ];
            let arrow = Shape::Polygon { points: &pts };
            p.fill(&arrow, pal.accent.intensity(UNLIT_ARROW));
            if fill > 0.0 && level > 0.0 {
                let far = back + side * al * fill;
                let clip = Rect::from_points(vec2(back.min(far), y - ah), vec2(back.max(far), y + ah));
                p.scoped(|p| {
                    p.clip(clip, 0.0);
                    p.fill(&arrow, pal.accent.intensity(level));
                });
            }
        }
    }

    /// The trip pair, the speed and its unit at the foot of the core.
    fn draw_speed(&self, p: &mut Painter<'_>, pal: &Palette) {
        let small = TextStyle::new(self.faces.digits, 18.0)
            .paint(pal.roles.ink.intensity(0.8))
            .tabular()
            .align(Align::Center, VAlign::CapMiddle);
        for (dx, metres) in [(-44.0, self.out.trip_m), (44.0, self.out.stint_m)] {
            let mut buf = [0u8; 5];
            let text = padded(Readout::distance(&self.sig, metres), 3, &mut buf);
            p.text(C + vec2(dx, 109.0), text, &small);
        }
        let (dist, speed) = match self.sig.unit {
            fh6_kit::SpeedUnit::Kmh => ("km", "km/h"),
            fh6_kit::SpeedUnit::Mph => ("mi", "mph"),
        };
        p.text(
            C + vec2(0.0, 109.0),
            dist,
            &label(self.faces.label, 10.0, lime_text(pal)),
        );
        let big = TextStyle::new(self.faces.digits, 43.0)
            .paint(pal.roles.ink)
            .tabular()
            .align(Align::Center, VAlign::CapMiddle);
        let mut buf = [0u8; 5];
        let text = padded(self.out.speed_shown, 3, &mut buf);
        p.text(C + vec2(0.0, 144.0), text, &big);
        p.text(
            C + vec2(92.0, 150.0),
            speed,
            &label(self.faces.label, 13.0, pal.roles.ink.intensity(0.8)),
        );
    }

    /// The G-meter's ticks, "G" and pendulum, level over its rendered housing.
    fn draw_gmeter(&self, p: &mut Painter<'_>, pal: &Palette) {
        let (c, r) = (geom::GC, geom::GR);
        let pivot = c + vec2(0.0, -r * 0.28);
        let lime = pal.accent.intensity(STATIC_LIME);
        for g in [-1.5_f32, -1.0, -0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0, 1.5] {
            let a = g.atan();
            let long = g == 0.0 || g.abs() == 1.0;
            let dir = vec2(a.sin(), a.cos());
            let r1 = r * if long { 0.74 } else { 0.69 };
            p.fill(
                &Shape::line(pivot + dir * (r * 0.60), pivot + dir * r1, if long { 2.6 } else { 1.6 }),
                lime,
            );
        }
        p.text(c + vec2(0.0, -r * 0.5), "G", &label(self.faces.label, 13.0, lime));
        let phi = finite(self.pendulum.value());
        let bob = pivot + vec2(phi.sin(), phi.cos()) * (r * 0.52);
        p.fill(&Shape::line(pivot, bob, 2.4), pal.roles.ink.intensity(0.75));
        p.fill(&Shape::circle(bob, 7.0), pal.accent);
        p.fill(&Shape::circle(pivot, 4.5), pal.roles.ink.intensity(0.75));
    }
}

/// The accent as small text: lifted to read on black, under the static cap.
fn lime_text(pal: &Palette) -> Color {
    pal.accent_text.intensity(0.75)
}

/// The G-meter's hardware without its render.
fn fallback_plate(p: &mut Painter<'_>, pal: &Palette) {
    let (c, r) = (geom::GC, geom::GR);
    let rim = pal.roles.ink.intensity(0.12);
    p.fill(
        &Shape::circle(c, r + 7.0),
        pal.roles.ink.intensity(0.01).with_alpha(1.0),
    );
    p.stroke(&Shape::circle(c, r + 7.0), rim, Stroke::rim_px(2.0));
    p.stroke(&Shape::circle(c, r * 0.86), rim, Stroke::rim_px(1.5));
}

/// The frame without its render: a dark body with a thin bright edge, its post, and the hub's
/// top in front of the body's lower border.
fn fallback_frame(p: &mut Painter<'_>, pal: &Palette) {
    let ink = pal.roles.ink;
    let body = Rect::from_xywh(C.x - W * 0.56, C.y - H * 0.5 - 0.09 * W, W * 1.12, H + 0.13 * W);
    let post = Rect::from_xywh(C.x - W * 0.125, body.max.y - 8.0, W * 0.25, 0.03 * W + 8.0);
    for r in [post, body] {
        let shape = Shape::round_rect(r, if r == body { 0.05 * W } else { 5.0 });
        p.fill(&shape, ink.intensity(0.006).with_alpha(1.0));
        p.stroke(&shape, ink.intensity(0.15), Stroke::rim_px(2.0));
    }
    let hub = hub_outline();
    let shape = Shape::Polygon { points: &hub };
    p.fill(&shape, ink.intensity(0.012).with_alpha(1.0));
    p.stroke(&shape, ink.intensity(0.15), Stroke::rim_px(2.0));
}

/// The hub's segment (`geom::HUB_*`) as a closed polygon round the cluster centre, on the stack.
fn hub_outline() -> [Vec2; 17] {
    use geom::{HUB_BOT, HUB_HALF, HUB_TOP};
    let s = HUB_BOT - HUB_TOP;
    let r = (HUB_HALF * HUB_HALF + s * s) / (2.0 * s);
    let cy = HUB_TOP + r;
    let t0 = (HUB_HALF / r).clamp(-1.0, 1.0).asin();
    let mut pts = [C; 17];
    for (i, q) in pts.iter_mut().enumerate() {
        let t = -t0 + 2.0 * t0 * i as f32 / 16.0;
        *q = C + vec2(r * t.sin(), cy - r * t.cos());
    }
    pts
}

/// `v`, or 0 when it is not a number, counted as a repair for the dash gates' G5.
fn finite(v: f32) -> f32 {
    fh6_kit::math::finite_or(v, 0.0)
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(KoenigseggGyro::new(setup))
}

#[cfg(test)]
mod tests;
