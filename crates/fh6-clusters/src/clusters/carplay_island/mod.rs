//! CarPlay Island (`ClusterTheme::CarplayIsland`), catalog row 53: Apple Vision category,
//! Liquid Glass family, cockpit.
//!
//! The twin-dial layout of Apple's CarPlay Ultra cluster (Aston Martin, 2025): a speed dial and a
//! rev dial under sapphire lenses, one clear card between them, and on top the island, a capsule
//! of glass that carries the rev indication. Board: Penpot page `07 · CarplayIsland`, round R7
//! (R0 passed 2026-12-15, ids in `README.md`). Research: `RESEARCH.md` (§10.1 for the measured
//! real display, §4 for the maths).
//!
//! Zone table (local 4K px round the anchor = board R7 px − (720, 320)):
//!
//! | Zone | Outline | Centre | Size | Glass (rise / edge / base) | Holds |
//! |---|---|---|---|---|---|
//! | Speed dial | disc | (−473.5, −30) | lens r 223; band r 196 × 16 over 261° | flat 8 / 10 / 6 | rank 2: speed digits cap 78, the unit, the fuel arc (r 229) and TRIP |
//! | Rev dial | disc | (473.5, −30) | as the speed dial | flat 8 / 10 / 6 | rank 1: the gear cap 160 in its centre; rank 3: the band; the shift zone; RPM; the tyre heat dot (r 229) |
//! | Card | rounded rect r 38 | (0, 2) | 446 × 352 | flat 10 / 12 / 6 | rank 4: the plan-view car, four tyre temperatures, the G dot, the toast |
//! | Island | pill | (0, −290) | 200 to 800 × 40 | flat 9 / 10 / 6 | rank 1: ten lamp seats over 696 px (pitch 77.33) |
//! | Neck | capsule | island to card | r up to 22 | flat 9 / 10 / 6 | the limiter only: the island fuses down to the card |
//! | Logo | zone | (0, 222) | 220 × 36 | – | rank 5: the car's logo or the custom name |
//!
//! Rev indication (rev-limiter spec section 7, board R7): the island is the shift light.
//! - **Rest:** a 200 px pill over the two centre seats, shown as dim dashes.
//! - **Build-up** (from stage 1 of the shift point): the glass stretches out from the centre on a
//!   critically damped spring (ω 14 rad/s, target fed forward by the rpm rate) and the seats it
//!   reaches light in the primary colour, one a side at a time.
//! - **Shift** (at `Signals::shift_rpm`): all ten seats lit in the shift colour, steady; the rev
//!   dial's zone and its top numeral turn the shift colour.
//! - **Limiter** (`Signals::on_limiter`): one fused bar with a white core, steady, and a neck of
//!   glass reaches down to the card. Nothing on this dash strobes; the gear takes the tokens'
//!   2 Hz limiter pulse (RL20).
//!
//! Every stage reads raw rpm against the shared `Signals` thresholds (RL8); the spring only moves
//! the glass. One colour per meaning: primary for revs and speed, `shift` for the shift and the
//! limiter, `caution` for tyre heat only.
use crate::clusters::liquid_glass::{aim_studio, studio_glass};
use crate::common::gball::GBall;
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use core::fmt::Write as _;
use fh6_kit::cluster::Setup;
use fh6_kit::math::finite_or;
use fh6_kit::optics::absorption_coefficient;
use fh6_kit::{
    deg, vec2, Align, Bloom, Cap, Cluster, Color, FontId, FontRole, FrameInput, Glow, Gradient, Hysteresis, ImageId,
    LayerOptions, Layout, Logo, OpticalGlass, Painter, Palette, Piece, Rect, Shape, Signals, Smoothed, SpeedUnit,
    Spring, SpringSpec, StackStr, TextStyle, Tween, VAlign, Vec2, View,
};

/// Lamp seats in the island.
const SEATS: usize = 10;
/// Distance between two seat centres (board R7: ten seats over 696 px).
const SEAT_PITCH: f32 = 77.333;
/// A lamp's core and its halo (board R7).
const LAMP: Vec2 = vec2(48.0, 10.0);
const LAMP_HALO: Vec2 = vec2(64.0, 26.0);
/// Half-widths of the island: at rest (round the two centre seats) and full (all ten).
const ISLAND_REST: f32 = 100.0;
const ISLAND_FULL: f32 = 400.0;
/// The island spring: critically damped at ω = 14 rad/s (period 2π / 14 s), so it never
/// overshoots and is within 5% after 0.339 s (`RESEARCH.md` §4).
const ISLAND_SPRING: SpringSpec = SpringSpec::critical(core::f32::consts::TAU / 14.0);
/// Seats lit a side during the build-up (the fifth lights at the shift point).
const BUILD_STEPS: f32 = 4.0;
/// Release hysteresis of every rev stage (rpm; tokens `revStages.hysteresisRpm`, RL10).
const RELEASE_RPM: f32 = 120.0;
/// Parallax of the depths: dials, card and island move 0, 2 and 4 px per g of lateral G.
const CARD_PX_PER_G: f32 = 2.0;
const ISLAND_PX_PER_G: f32 = 4.0;
/// G at which the parallax, the light rig and the G dot stop.
const G_LIMIT: f32 = 1.5;
/// The G dot moves 40 px per g (board R7), at most to the outer ring.
const G_DOT_PX_PER_G: f32 = 40.0;
const G_RING: f32 = 92.0;
/// Opacity of the black core under a piece that holds figures.
const CORE_ALPHA: f32 = 0.92;
/// The brightest a part that never changes may show (relative luminance; tokens
/// `motion.idle.staticLumaMaxPct`).
const STATIC_LUMA: f32 = 0.19;
/// Smallest cap height of a label or a readout (px), as the pilot's.
const MIN_CAP: f32 = 22.0;
/// Tyre temperature (°C) from which a tyre reads hot.
const TYRE_HOT_C: f32 = 100.0;
/// The tyre-heat dot's scale on the rev dial's foot arc (°C).
const TYRE_SCALE_C: (f32, f32) = (30.0, 120.0);
/// A new top speed shows as a toast for this long (s), once the speed has dropped this far below
/// the new record (display units), and only from `TOAST_FLOOR` up.
const TOAST_S: f32 = 2.0;
const TOAST_DROP: f32 = 3.0;
const TOAST_FLOOR: f32 = 60.0;
/// Hold band of the RPM readout (rpm): the figure changes only once the rpm has moved this far.
const RPM_HOLD: f32 = 100.0;
/// Bloom strength of the two bands: a faint halo (board R7), well under the lamps' full bloom.
const BAND_BLOOM: f32 = 0.3;
/// Metres in a mile.
const METRES_PER_MILE: f32 = 1609.344;

/// One dial (local 4K px).
#[derive(Debug, Clone, Copy, PartialEq)]
struct DialGeom {
    lens_r: f32,
    band_r: f32,
    band_w: f32,
    tick_r: (f32, f32),
    numeral_r: f32,
    foot_r: f32,
    foot_w: f32,
}

const DIAL: DialGeom = DialGeom {
    lens_r: 223.0,
    band_r: 196.0,
    band_w: 16.0,
    tick_r: (210.0, 217.0),
    numeral_r: 160.0,
    foot_r: 229.0,
    foot_w: 5.0,
};

/// The dials' scale runs clockwise from 139.5° (lower left) over 261°, open at the bottom
/// (`RESEARCH.md` §10.1); the foot arc runs from 60° to 120° under it.
const SWEEP_START: f32 = 139.5;
const SWEEP: f32 = 261.0;
const FOOT_START: f32 = 60.0;
const FOOT_SWEEP: f32 = 60.0;

/// The layout (local 4K px round the anchor).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    speed: Vec2,
    rev: Vec2,
    card: Rect,
    card_r: f32,
    island_y: f32,
    island_h: f32,
    logo: Rect,
    speed_cap: f32,
    speed_y: f32,
    unit_y: f32,
    gear_cap: f32,
    gear_y: f32,
    readout_y: f32,
    car: Vec2,
}

const COCKPIT: Geom = Geom {
    speed: vec2(-473.5, -30.0),
    rev: vec2(473.5, -30.0),
    card: Rect {
        min: vec2(-223.0, -174.0),
        max: vec2(223.0, 178.0),
    },
    card_r: 38.0,
    island_y: -290.0,
    island_h: 40.0,
    logo: Rect {
        min: vec2(-110.0, 204.0),
        max: vec2(110.0, 240.0),
    },
    speed_cap: 78.0,
    speed_y: -35.0,
    unit_y: 30.0,
    gear_cap: 160.0,
    gear_y: -48.0,
    readout_y: 152.0,
    car: vec2(0.0, 10.0),
};

/// Hood: not in the catalog for this dash; if a user picks it there, the cockpit layout is
/// scaled to the hood envelope's height.
const HOOD_SCALE: f32 = 400.0 / 560.0;

impl Geom {
    /// Centre x of seat `i` (0 is the leftmost).
    fn seat_x(i: usize) -> f32 {
        (i as f32 - (SEATS as f32 - 1.0) * 0.5) * SEAT_PITCH
    }

    /// Distance from the centre of the `k`th seat a side (1 = beside the centre).
    fn seat_offset(k: usize) -> f32 {
        (k as f32 - 0.5) * SEAT_PITCH
    }
}

/// The faces this dash sets.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    figures: FontId,
    figures_bold: FontId,
    label: FontId,
    label_bold: FontId,
    wide: FontId,
    role_display: FontId,
}

/// Where the revs are, as the board's stages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Rest,
    /// Seats lit a side, 1..=4.
    Build(u8),
    Shift,
    Limiter,
}

impl Stage {
    fn lit_a_side(self) -> usize {
        match self {
            Stage::Rest => 0,
            Stage::Build(n) => usize::from(n),
            Stage::Shift | Stage::Limiter => SEATS / 2,
        }
    }

    fn over_shift(self) -> bool {
        matches!(self, Stage::Shift | Stage::Limiter)
    }
}

/// The share of the build-up (0 at stage 1 of the shift point, 1 at the shift point) at `rpm`.
fn build_share(sig: &Signals, stage1: f32, rpm: f32) -> f32 {
    let shift = sig.shift_rpm.max(1.0);
    let from = stage1.clamp(0.0, 0.99) * shift;
    let f = (rpm - from) / (shift - from).max(1.0);
    finite_or(f, 0.0)
}

/// The stage at `rpm`, without hysteresis.
fn stage_at(sig: &Signals, stage1: f32, rpm: f32) -> Stage {
    if sig.on_limiter {
        return Stage::Limiter;
    }
    if !sig.no_shift_cue && sig.shift_rpm > 0.0 && rpm >= sig.shift_rpm {
        return Stage::Shift;
    }
    let f = build_share(sig, stage1, rpm);
    if f <= 0.0 || sig.shift_rpm <= 0.0 {
        Stage::Rest
    } else {
        Stage::Build(((f * BUILD_STEPS).ceil()).clamp(1.0, BUILD_STEPS) as u8)
    }
}

/// The stage this frame: it rises on the frame `rpm` crosses a threshold and falls only once
/// `rpm` is `RELEASE_RPM` below it (RL9, RL10). The limiter state is the shared latch's.
fn next_stage(held: Stage, sig: &Signals, stage1: f32) -> Stage {
    let rpm = finite_or(sig.rpm, 0.0);
    let up = stage_at(sig, stage1, rpm);
    if sig.on_limiter {
        return Stage::Limiter;
    }
    let down = stage_at(sig, stage1, rpm + RELEASE_RPM);
    let rank = |s: Stage| match s {
        Stage::Rest => 0,
        Stage::Build(n) => i32::from(n),
        Stage::Shift => 5,
        Stage::Limiter => 6,
    };
    let held = if held == Stage::Limiter { Stage::Shift } else { held };
    if rank(held) < rank(up) {
        up
    } else if rank(held) > rank(down) {
        down
    } else {
        held
    }
}

/// `ink` dimmed so that it shows at most at [`STATIC_LUMA`] on black (light scaled, coverage
/// kept, as the pilot's `static_ink`).
fn static_ink(ink: Color, level: f32) -> Color {
    let seen = ink.luminance() * ink.a.clamp(0.0, 1.0);
    let want = STATIC_LUMA * level;
    if seen > want {
        ink.intensity(want / seen.max(1e-6))
    } else {
        ink
    }
}

/// Writes `value` with a thousands separator (`7,950`).
fn write_grouped(out: &mut StackStr<16>, value: i64) {
    out.clear();
    let v = value.clamp(0, 999_999);
    if v >= 1000 {
        let _ = write!(out, "{},{:03}", v / 1000, v % 1000);
    } else {
        let _ = write!(out, "{v}");
    }
}

/// Loads this dash's studio environment, when the assets folder holds it.
fn load_studio(setup: &mut Setup<'_>) -> Option<ImageId> {
    let path = setup
        .assets?
        .join("clusters")
        .join("carplay_island")
        .join("studio_env.png");
    if !path.is_file() {
        tracing::debug!(path = %path.display(), "no CarPlay Island studio: the analytic studio lights the glass");
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            tracing::warn!(%error, "the CarPlay Island studio did not load");
            None
        }
    }
}

/// The session's trip and top speed, and the toast that a new top speed raises.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Session {
    /// Metres driven since the dash was built (∫ speed dt, from the verified speed).
    metres: f32,
    /// The record, and the peak of the current climb past it (display units).
    top: f32,
    peak: f32,
    /// Seconds left on the toast, and the record it shows.
    toast_left: f32,
    toast_value: i64,
}

impl Session {
    fn new() -> Self {
        Self {
            metres: 0.0,
            top: 0.0,
            peak: 0.0,
            toast_left: 0.0,
            toast_value: 0,
        }
    }

    fn update(&mut self, sig: &Signals, dt: f32) {
        self.metres += finite_or(sig.speed_ms, 0.0).max(0.0) * dt;
        let speed = finite_or(sig.speed, 0.0).max(0.0);
        self.toast_left = (self.toast_left - dt).max(0.0);
        if speed > self.top {
            self.peak = self.peak.max(speed);
        }
        // The record is set once the climb is over: the speed has fallen back from its peak.
        if self.peak > self.top && speed < self.peak - TOAST_DROP {
            if self.peak >= TOAST_FLOOR && self.top >= TOAST_FLOOR * 0.5 {
                self.toast_left = TOAST_S;
                self.toast_value = self.peak.round() as i64;
            }
            self.top = self.peak;
        }
    }

    /// The trip in tenths of the display unit's distance.
    fn trip_tenths(&self, unit: SpeedUnit) -> i64 {
        let d = match unit {
            SpeedUnit::Mph => self.metres / METRES_PER_MILE,
            SpeedUnit::Kmh => self.metres / 1000.0,
        };
        (finite_or(d, 0.0) * 10.0).floor().clamp(0.0, 99_999.0) as i64
    }
}

/// The CarPlay Island cluster.
#[derive(Debug, Clone)]
pub struct CarplayIsland {
    faces: Faces,
    sig: Signals,
    palette: Palette,
    view: View,
    glass: OpticalGlass,
    light: VirtualLight,
    lean: [Spring; 2],
    stage: Stage,
    stage1: f32,
    /// The island's half-width on its spring, and the target it chases.
    island: Spring,
    island_target: f32,
    /// The neck to the card on the limiter (0 apart, 1 fused).
    neck: Spring,
    /// Lateral G for the parallax.
    parallax: Smoothed<f32>,
    speed_band: Spring,
    rev_band: Spring,
    gear: HeroGear,
    speed: TabularSpeed,
    gball: GBall,
    rpm_held: Hysteresis,
    rpm_shown: i64,
    /// Tyre temperatures in °C (fl, fr, rl, rr), `None` while the packet sends none.
    tyres: Option<[i64; 4]>,
    tyre_held: [Hysteresis; 4],
    fuel: Option<f32>,
    session: Session,
    show: Tween,
    fresh: bool,
    logo: Logo,
    environment: Option<ImageId>,
    label_cap: f32,
    tracking: f32,
}

impl CarplayIsland {
    /// Builds the cluster: faces, springs and the studio environment.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let environment = load_studio(setup);
        let t = setup.tokens;
        let palette = Palette::family(t, "liquidGlass");
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 700, false).unwrap_or(display),
            speed: setup.fonts.find("Saira", 500, false).unwrap_or(display),
            figures: setup.fonts.find("Saira", 400, false).unwrap_or(display),
            figures_bold: setup.fonts.find("Saira", 600, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            label_bold: setup.fonts.find("Titillium Web", 700, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        let mut show = Tween::new(t.durations.materialize);
        show.restart();
        Self {
            faces,
            sig: Signals::default(),
            palette,
            view: View::Cockpit,
            glass: t.optical_glass(&palette),
            light: VirtualLight::new(t),
            lean: [Spring::new(t.springs.light, 0.0), Spring::new(t.springs.light, 0.0)],
            stage: Stage::Rest,
            stage1: palette.stages[0],
            island: Spring::new(ISLAND_SPRING, ISLAND_REST),
            island_target: ISLAND_REST,
            neck: Spring::new(t.springs.fluid_slosh, 0.0),
            parallax: Smoothed::new(0.0, 0.08),
            speed_band: Spring::new(t.springs.needle, 0.0),
            rev_band: Spring::new(t.springs.needle, 0.0),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            gball: GBall::new(t),
            rpm_held: Hysteresis::new(0.0, RPM_HOLD),
            rpm_shown: 0,
            tyres: None,
            tyre_held: [Hysteresis::new(0.0, 0.6); 4],
            fuel: None,
            session: Session::new(),
            show,
            fresh: true,
            logo: Logo::default(),
            environment,
            label_cap: (t.type_scale.unit * 1.2).max(MIN_CAP),
            tracking: t.type_scale.label_tracking,
        }
    }

    /// The top of the rev scale: the limiter rounded up to the next 1000 rpm.
    fn rev_top(&self) -> f32 {
        let max = finite_or(self.sig.max_rpm, 0.0).max(1000.0);
        (max / 1000.0).ceil() * 1000.0
    }

    /// The top of the speed scale and its numeral and tick steps, in the display unit.
    fn speed_scale(&self) -> (f32, f32, f32) {
        match self.sig.unit {
            SpeedUnit::Mph => (220.0, 40.0, 10.0),
            SpeedUnit::Kmh => (360.0, 60.0, 15.0),
        }
    }

    /// The island's target half-width for this frame and the rate at which it moves (px/s).
    fn island_goal(&self) -> (f32, f32) {
        let sig = &self.sig;
        match self.stage {
            Stage::Shift | Stage::Limiter => (ISLAND_FULL, 0.0),
            Stage::Rest => (ISLAND_REST, 0.0),
            Stage::Build(_) => {
                let f = build_share(sig, self.stage1, finite_or(sig.rpm, 0.0)).clamp(0.0, 1.0);
                let shift = sig.shift_rpm.max(1.0);
                let span = (shift - self.stage1.clamp(0.0, 0.99) * shift).max(1.0);
                let rate = finite_or(sig.rpm_rate, 0.0) / span * (ISLAND_FULL - ISLAND_REST);
                (ISLAND_REST + (ISLAND_FULL - ISLAND_REST) * f, rate)
            }
        }
    }

    fn shown(&self) -> f32 {
        let k = 1.0 - self.show.progress();
        1.0 - k * k * k
    }

    /// Where the card and the island sit this frame (parallax).
    fn offsets(&self) -> (f32, f32) {
        let g = self.parallax.value().clamp(-G_LIMIT, G_LIMIT);
        (g * CARD_PX_PER_G, g * ISLAND_PX_PER_G)
    }
}

impl Cluster for CarplayIsland {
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
        self.stage1 = self.palette.stages[0];
        self.view = input.view;
        if input.fonts.display != self.faces.role_display {
            self.faces.gear = input.fonts.display;
            self.faces.speed = input.fonts.display;
            self.faces.figures = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }

        self.stage = next_stage(self.stage, &sig, self.stage1);
        let (goal, rate) = self.island_goal();
        self.island_target = goal;
        let top = self.rev_top();
        let rev_frac = (finite_or(sig.rpm, 0.0) / top).clamp(0.0, 1.0);
        let (speed_top, _, _) = self.speed_scale();
        let speed_frac = (finite_or(sig.speed, 0.0) / speed_top).clamp(0.0, 1.0);
        if self.fresh {
            self.island.reset(goal);
            self.rev_band.reset(rev_frac);
            self.speed_band.reset(speed_frac);
            self.gear.snap(sig.gear);
            self.fresh = false;
        }
        self.island.update_tracking(goal, rate, dt);
        self.rev_band
            .update_tracking(rev_frac, finite_or(sig.rpm_rate, 0.0) / top, dt);
        self.speed_band.update(speed_frac, dt);
        self.neck
            .update(if self.stage == Stage::Limiter { 1.0 } else { 0.0 }, dt);
        self.parallax.update(finite_or(sig.g_lat, 0.0), dt);
        self.gear.update_on_limiter(sig.gear, sig.on_limiter, dt);
        self.speed.update(sig.speed);
        self.gball.update(&sig, dt);
        self.show.update(dt);
        self.session.update(&sig, dt);

        let held = self.rpm_held.update(finite_or(sig.rpm, 0.0)) as f32;
        self.rpm_shown = ((held / 50.0).round() * 50.0).clamp(0.0, 99_950.0) as i64;

        // Tyre temperatures: the packet's are Fahrenheit (as `review::RaceState::tyre_f`); all
        // four at 0 means the game sends none.
        let car = input.telemetry;
        let raw = [car.tire_temp_fl, car.tire_temp_fr, car.tire_temp_rl, car.tire_temp_rr];
        if raw.iter().all(|t| finite_or(*t, 0.0) == 0.0) {
            self.tyres = None;
        } else {
            let mut out = [0_i64; 4];
            for ((o, h), t) in out.iter_mut().zip(self.tyre_held.iter_mut()).zip(raw) {
                *o = h.update((finite_or(t, 32.0) - 32.0) / 1.8);
            }
            self.tyres = Some(out);
        }
        let fuel = finite_or(car.fuel, 0.0);
        self.fuel = (fuel > 0.0).then_some(fuel.clamp(0.0, 1.0));

        // The light rig: lateral G swings it, acceleration leans the key light.
        let op = &input.tokens.optics;
        self.light.update(sig.g_lat, dt);
        let lean = |g: f32| (finite_or(g, 0.0) / G_LIMIT).clamp(-1.0, 1.0) * G_LIMIT * op.tilt_per_g;
        self.lean[0].update(lean(sig.g_long), dt);
        self.lean[1].update(lean(sig.g_lat), dt);
        let token_glass = input.tokens.optical_glass(&self.palette);
        let mut glass = studio_glass(token_glass, self.environment, self.palette.primary);
        aim_studio(
            &mut glass,
            self.light.angle(),
            op.key_elevation,
            vec2(self.lean[0].value(), self.lean[1].value()),
        );
        glass.materialize = self.shown();
        // Clear glass over figures: no lean to the palette's hue.
        glass.absorption = [absorption_coefficient(op.clarity, op.tint_depth); 3];
        self.glass = glass;
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = &COCKPIT;
        p.scoped(|p| {
            if self.view == View::Hood {
                p.translate(vec2(0.0, -20.0));
                p.scale(HOOD_SCALE);
                p.translate(vec2(0.0, 40.0));
            }
            let pal = self.palette;
            self.draw_cores(p, g);
            self.draw_dial_furniture(p, g, &pal);
            self.draw_lights(p, g, &pal);
            self.draw_card(p, g, &pal);
            self.draw_readouts(p, g, &pal);
            self.draw_glass(p, g);
            self.draw_feet(p, g, &pal);
            logo_zone(p, g.logo, &self.logo, self.faces.wide, LogoVariant::Full, &pal);
        });
    }

    fn animating(&self) -> bool {
        self.show.running()
            || self.gear.animating()
            || self.gball.animating()
            || self.session.toast_left > 0.0
            || !self.island.settled(self.island_target, 0.2)
            || !self
                .neck
                .settled(if self.stage == Stage::Limiter { 1.0 } else { 0.0 }, 0.002)
            || !self.rev_band.settled(self.rev_band.value(), 1e-4)
            || self.rev_band.velocity().abs() > 1e-4
            || self.speed_band.velocity().abs() > 1e-4
    }
}

impl CarplayIsland {
    /// Black cores under the dials and the card: figures keep their contrast over a bright cabin.
    fn draw_cores(&self, p: &mut Painter<'_>, g: &Geom) {
        let black = self.palette.roles.oled_black.with_alpha(CORE_ALPHA);
        let soft = Glow {
            sigma: 6.0,
            intensity: 1.0,
            fill_inside: true,
        };
        for c in [g.speed, g.rev] {
            p.glow(&Shape::circle(c, DIAL.lens_r - 12.0), black, soft);
        }
        let (dx, _) = self.offsets();
        let card = g.card.translate(vec2(dx, 0.0)).inset(10.0);
        p.glow(&Shape::round_rect(card, g.card_r - 10.0), black, soft);
    }

    /// Tracks, ticks, numerals and the rev dial's shift zone (everything that does not glow).
    fn draw_dial_furniture(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let start = deg(SWEEP_START);
        let sweep = deg(SWEEP);
        let track = pal.primary.intensity(0.06);
        let tick_ink = static_ink(roles.ink_muted, 0.4);
        let numeral_lit = static_ink(roles.ink, 1.0);
        let numeral_dim = static_ink(roles.ink, 0.62);
        let numeral_style = |ink: Color| {
            TextStyle::new(self.faces.label, MIN_CAP)
                .paint(ink)
                .align(Align::Center, VAlign::CapMiddle)
        };
        let mut buf: StackStr<16> = StackStr::new();
        for c in [g.speed, g.rev] {
            p.fill(
                &Shape::arc(c, DIAL.band_r, DIAL.band_w, start, sweep, Cap::Round),
                track,
            );
            p.stroke(
                &Shape::circle(c, DIAL.lens_r),
                roles.ink.intensity(0.04),
                fh6_kit::Stroke::new(1.0),
            );
        }

        // Speed dial.
        let (top, label_step, tick_step) = self.speed_scale();
        let ticks = (top / tick_step).round() as usize;
        for i in 0..=ticks {
            let a = start + sweep * i as f32 / ticks as f32;
            p.fill(
                &Shape::line(
                    Vec2::polar(g.speed, DIAL.tick_r.0, a),
                    Vec2::polar(g.speed, DIAL.tick_r.1, a),
                    2.0,
                ),
                tick_ink,
            );
        }
        let reached = finite_or(self.sig.speed, 0.0);
        let labels = (top / label_step).floor() as usize;
        for i in 0..=labels {
            let v = label_step * i as f32;
            let a = start + sweep * v / top;
            let ink = if i > 0 && v <= reached {
                numeral_lit
            } else {
                numeral_dim
            };
            buf.clear();
            let _ = write!(buf, "{}", v as i64);
            p.text(
                Vec2::polar(g.speed, DIAL.numeral_r, a),
                buf.as_str(),
                &numeral_style(ink),
            );
        }

        // Rev dial: ticks every 500 rpm, numerals every 1000 (2000 above 10,000), the shift zone
        // from the live shift point to the limiter.
        let rev_top = self.rev_top();
        let step = if rev_top > 10_000.0 { 2000.0 } else { 1000.0 };
        let shift = self.sig.shift_rpm;
        let limiter = if self.sig.limiter_rpm > 0.0 {
            self.sig.limiter_rpm
        } else {
            self.sig.max_rpm
        };
        let zone_from = (shift / rev_top).clamp(0.0, 1.0);
        let zone_to = (limiter / rev_top).clamp(0.0, 1.0);
        let over = self.stage.over_shift();
        if zone_to - zone_from > 1e-3 && !self.sig.no_shift_cue {
            let zone = if over {
                pal.shift.intensity(0.55)
            } else {
                pal.shift.intensity(0.16)
            };
            p.fill(
                &Shape::arc(
                    g.rev,
                    DIAL.band_r,
                    DIAL.band_w,
                    start + sweep * zone_from,
                    sweep * (zone_to - zone_from),
                    Cap::Butt,
                ),
                zone,
            );
        }
        let half = (rev_top / 500.0).round() as usize;
        for i in 0..=half {
            let rpm = 500.0 * i as f32;
            let a = start + sweep * rpm / rev_top;
            let in_zone = rpm >= shift && over;
            let ink = if in_zone { pal.shift.intensity(0.8) } else { tick_ink };
            p.fill(
                &Shape::line(
                    Vec2::polar(g.rev, DIAL.tick_r.0, a),
                    Vec2::polar(g.rev, DIAL.tick_r.1, a),
                    2.0,
                ),
                ink,
            );
        }
        // Numerals stop at the car's own top (board R7: 0 to 8 on an 8,700 rpm engine).
        let label_top = if limiter > 0.0 { limiter.min(rev_top) } else { rev_top };
        let rpm = finite_or(self.sig.rpm, 0.0);
        let mut v = 0.0;
        while v <= label_top + 1.0 {
            let a = start + sweep * v / rev_top;
            let ink = if v >= shift && over {
                pal.shift
            } else if v > 0.0 && v <= rpm {
                numeral_lit
            } else {
                numeral_dim
            };
            buf.clear();
            let _ = write!(buf, "{}", (v / 1000.0) as i64);
            p.text(Vec2::polar(g.rev, DIAL.numeral_r, a), buf.as_str(), &numeral_style(ink));
            v += step;
        }
    }

    /// Everything that glows, in one bloom layer: the two bands, the island's lamps, the speed
    /// and the gear.
    fn draw_lights(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let start = deg(SWEEP_START);
        let sweep = deg(SWEEP);
        let head = pal.roles.ink;
        let band = |p: &mut Painter<'_>, c: Vec2, from: f32, to: f32, color: Color| {
            if (to - from) * DIAL.band_r * sweep < 1.0 {
                return;
            }
            let (a0, a1) = (start + sweep * from, start + sweep * to);
            p.fill(
                &Shape::arc(c, DIAL.band_r, DIAL.band_w, a0, a1 - a0, Cap::Round),
                Gradient::linear(Vec2::polar(c, DIAL.band_r, a0), Vec2::polar(c, DIAL.band_r, a1))
                    .stop(0.0, color.intensity(0.7))
                    .stop(1.0, color),
            );
        };
        // The bands bloom softly; the board's bands carry a faint halo, not a glow.
        let soft = LayerOptions {
            bloom: Some(Bloom {
                threshold: 0.7,
                intensity: BAND_BLOOM,
            }),
            ..LayerOptions::default()
        };
        p.layer(soft, |p| {
            // Speed band.
            let s = self.speed_band.value().clamp(0.0, 1.0);
            band(p, g.speed, 0.0, s, pal.primary);
            if s > 0.002 {
                p.fill(
                    &Shape::circle(Vec2::polar(g.speed, DIAL.band_r, start + sweep * s), 5.0),
                    head,
                );
            }
            // Rev band: primary to the shift point, the shift colour past it.
            let r = self.rev_band.value().clamp(0.0, 1.0);
            let shift = (self.sig.shift_rpm / self.rev_top()).clamp(0.0, 1.0);
            if self.sig.no_shift_cue || r <= shift {
                band(p, g.rev, 0.0, r, pal.primary);
            } else {
                band(p, g.rev, 0.0, shift, pal.primary);
                band(p, g.rev, shift, r, pal.shift);
            }
            if r > 0.002 {
                p.fill(
                    &Shape::circle(Vec2::polar(g.rev, DIAL.band_r, start + sweep * r), 5.0),
                    head,
                );
            }
        });
        // The lamps are the one light source that glows in full.
        p.layer(LayerOptions::bloom(), |p| self.draw_lamps(p, g, pal));
        // The figures stay crisp (board R7): no bloom on the speed or the gear.
        self.speed.draw(
            p,
            vec2(g.speed.x, g.speed_y),
            self.faces.speed,
            g.speed_cap,
            pal.roles.ink,
            None,
        );
        self.gear
            .draw(p, vec2(g.rev.x, g.gear_y), self.faces.gear, g.gear_cap, pal);
    }

    /// The island's lamps under its glass.
    fn draw_lamps(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let (_, dx) = self.offsets();
        let y = g.island_y;
        if self.stage == Stage::Limiter {
            // One fused bar with a white core.
            let halo = Rect::from_center_size(vec2(dx, y), vec2(748.0, 22.0));
            p.glow(&Shape::round_rect(halo, 11.0), pal.shift.fade(0.6), Glow::new(6.0, 0.8));
            p.fill(
                &Shape::round_rect(Rect::from_center_size(vec2(dx, y), vec2(744.0, 14.0)), 7.0),
                pal.shift,
            );
            p.fill(
                &Shape::round_rect(Rect::from_center_size(vec2(dx, y), vec2(736.0, 10.0)), 5.0),
                pal.roles.ink,
            );
            return;
        }
        let lit = self.stage.lit_a_side();
        let reach = self.island.value().clamp(ISLAND_REST, ISLAND_FULL);
        let color = if self.stage.over_shift() {
            pal.shift
        } else {
            pal.primary
        };
        let off = static_ink(pal.roles.ink_ghost, 0.25);
        for i in 0..SEATS {
            let x = Geom::seat_x(i);
            let k = if x < 0.0 {
                (-x / SEAT_PITCH + 0.5).round() as usize
            } else {
                (x / SEAT_PITCH + 0.5).round() as usize
            };
            let c = vec2(x + dx, y);
            if k <= lit {
                p.fill(
                    &Shape::round_rect(Rect::from_center_size(c, LAMP_HALO), LAMP_HALO.y * 0.5),
                    Gradient::radial(c, LAMP_HALO.x * 0.5)
                        .stop(0.0, pal.roles.ink)
                        .stop(0.35, color)
                        .stop(1.0, color.with_alpha(0.0)),
                );
                p.fill(
                    &Shape::round_rect(Rect::from_center_size(c, LAMP), LAMP.y * 0.5),
                    pal.roles.ink.intensity(0.92),
                );
            } else if Geom::seat_offset(k) + LAMP.x * 0.5 <= reach {
                p.fill(&Shape::round_rect(Rect::from_center_size(c, LAMP), LAMP.y * 0.5), off);
            }
        }
    }

    /// The card's content: the plan-view car, its tyres and temperatures, the G dot and the toast.
    fn draw_card(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let (dx, _) = self.offsets();
        let c = g.car + vec2(dx, 0.0);
        // G rings and the plan-view car.
        p.stroke(
            &Shape::circle(c, G_RING),
            static_ink(roles.hairline, 0.35),
            fh6_kit::Stroke::new(1.5),
        );
        let body = [
            c + vec2(-33.0, -86.0),
            c + vec2(-18.0, -104.0),
            c + vec2(0.0, -110.0),
            c + vec2(18.0, -104.0),
            c + vec2(33.0, -86.0),
            c + vec2(40.0, 100.0),
            c + vec2(22.0, 116.0),
            c + vec2(0.0, 121.0),
            c + vec2(-22.0, 116.0),
            c + vec2(-40.0, 100.0),
        ];
        // A near-black navy body (board R7), its outline the only light on it.
        p.fill(
            &Shape::Polygon { points: &body },
            roles.oled_black.lerp(pal.primary, 0.035),
        );
        p.fill(
            &Shape::Polyline {
                points: &body,
                width: 2.0,
                closed: true,
            },
            static_ink(roles.ink_muted, 0.5),
        );
        let glass_ink = static_ink(roles.hairline, 0.14);
        let screen = [
            c + vec2(-28.0, -34.0),
            c + vec2(0.0, -46.0),
            c + vec2(28.0, -34.0),
            c + vec2(26.0, -2.0),
            c + vec2(-26.0, -2.0),
        ];
        p.fill(&Shape::Polygon { points: &screen }, glass_ink);
        let rear = [
            c + vec2(-26.0, 56.0),
            c + vec2(26.0, 56.0),
            c + vec2(28.0, 76.0),
            c + vec2(-28.0, 76.0),
        ];
        p.fill(&Shape::Polygon { points: &rear }, glass_ink);

        // Tyres and their temperatures.
        let corners = [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];
        let temp_cap = MIN_CAP;
        for (i, (sx, sy)) in corners.into_iter().enumerate() {
            let tyre_y = if sy < 0.0 { -62.0 } else { 62.0 };
            let tyre = Rect::from_center_size(c + vec2(sx * 46.0, tyre_y), vec2(14.0, 32.0));
            let temp = self.tyres.map(|t| t[i]);
            let hot = temp.is_some_and(|t| t as f32 >= TYRE_HOT_C);
            let tyre_ink = if hot { roles.caution } else { pal.primary.intensity(0.7) };
            p.fill(&Shape::round_rect(tyre, 5.0), tyre_ink);
            if let Some(t) = temp {
                let mut buf: StackStr<16> = StackStr::new();
                let _ = write!(buf, "{}°C", t.clamp(-99, 999));
                let style = TextStyle::new(
                    if hot {
                        self.faces.figures_bold
                    } else {
                        self.faces.figures
                    },
                    temp_cap,
                )
                .paint(if hot { roles.caution } else { roles.ink })
                .align(Align::Center, VAlign::CapMiddle);
                let at = c + vec2(sx * 132.0, if sy < 0.0 { -62.0 } else { 62.0 });
                p.text(at, buf.as_str(), &style);
                if hot {
                    let tip = at + vec2(-58.0, -16.0);
                    let tri = [tip + vec2(-8.0, 7.0), tip + vec2(0.0, -7.0), tip + vec2(8.0, 7.0)];
                    p.fill(&Shape::Polygon { points: &tri }, roles.caution);
                }
            }
        }

        // The G dot.
        let ball = self.gball.ball() * G_DOT_PX_PER_G;
        let len = ball.length();
        let ball = if len > G_RING { ball * (G_RING / len) } else { ball };
        p.fill(&Shape::circle(c + ball, 9.0), roles.ink);

        // The toast: a new top speed.
        if self.session.toast_left > 0.0 {
            let k = (self.session.toast_left / 0.25)
                .min(1.0)
                .min((TOAST_S - self.session.toast_left) / 0.15 + 0.0)
                .clamp(0.0, 1.0);
            let mut buf: StackStr<48> = StackStr::new();
            let _ = write!(
                buf,
                "NEW TOP SPEED · {} {}",
                self.session.toast_value,
                self.sig.unit.label()
            );
            let style = TextStyle::new(self.faces.label_bold, MIN_CAP)
                .paint(roles.ink.intensity(k))
                .tracking(0.03)
                .align(Align::Center, VAlign::CapMiddle);
            p.text(vec2(dx, g.card.min.y + 51.0), buf.as_str(), &style);
        }
    }

    /// Draws `label` and `value` as one centred group at baseline-ish `y` (cap middle).
    fn draw_pair(&self, p: &mut Painter<'_>, center: Vec2, label: &str, value: &str, pal: &Palette) {
        let label_style = TextStyle::new(self.faces.label, self.label_cap)
            .paint(static_ink(pal.roles.ink, 0.62))
            .tracking(self.tracking * 0.5)
            .align(Align::Left, VAlign::CapMiddle);
        let value_style = TextStyle::new(self.faces.label_bold, self.label_cap)
            .paint(pal.roles.ink.intensity(0.86))
            .align(Align::Left, VAlign::CapMiddle)
            .tabular();
        let gap = self.label_cap * 0.6;
        let lw = p.measure(label, &label_style).width;
        let vw = p.measure(value, &value_style).width;
        let x0 = center.x - (lw + gap + vw) * 0.5;
        p.text(vec2(x0, center.y), label, &label_style);
        p.text(vec2(x0 + lw + gap, center.y), value, &value_style);
    }

    /// The unit, TRIP, RPM and G readouts.
    fn draw_readouts(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let unit = TextStyle::new(self.faces.label_bold, self.label_cap)
            .paint(pal.roles.ink.intensity(0.86))
            .tracking(0.1)
            .align(Align::Center, VAlign::CapTop);
        p.text(vec2(g.speed.x, g.unit_y), self.sig.unit.label(), &unit);

        let mut buf: StackStr<16> = StackStr::new();
        let tenths = self.session.trip_tenths(self.sig.unit);
        let short = match self.sig.unit {
            SpeedUnit::Mph => "mi",
            SpeedUnit::Kmh => "km",
        };
        let _ = write!(buf, "{}.{} {short}", tenths / 10, tenths % 10);
        self.draw_pair(p, vec2(g.speed.x, g.readout_y), "TRIP", buf.as_str(), pal);

        write_grouped(&mut buf, self.rpm_shown);
        self.draw_pair(p, vec2(g.rev.x, g.readout_y), "RPM", buf.as_str(), pal);

        let (dx, _) = self.offsets();
        let centi = self.gball.total_centi_g().clamp(0, 999);
        buf.clear();
        let _ = write!(buf, "{}.{:02}", centi / 100, centi % 100);
        // Above the card's 12 px bevel, so the glass's edge does not bend the figure.
        self.draw_pair(p, vec2(dx, g.readout_y - 10.0), "G", buf.as_str(), pal);
    }

    /// The glass: two dial lenses, the card and the island (fused to the card on the limiter).
    fn draw_glass(&self, p: &mut Painter<'_>, g: &Geom) {
        let glass = self.glass;
        let (card_dx, island_dx) = self.offsets();
        let half = self.island.value().clamp(ISLAND_REST, ISLAND_FULL);
        let island = Rect::from_center_size(vec2(island_dx, g.island_y), vec2(half * 2.0, g.island_h));
        let card = g.card.translate(vec2(card_dx, 0.0));
        let lenses = [
            Piece::circle(g.speed, DIAL.lens_r).section(8.0, 10.0, 6.0),
            Piece::circle(g.rev, DIAL.lens_r).section(8.0, 10.0, 6.0),
        ];
        let neck = self.neck.value().clamp(0.0, 1.0);
        p.layer(LayerOptions::glass(0.0), |p| {
            for lens in &lenses {
                p.fill(
                    &Shape::Blob {
                        pieces: core::slice::from_ref(lens),
                        smooth: 0.0,
                    },
                    glass,
                );
            }
            let card_piece = Piece::round_rect(card, g.card_r).section(10.0, 12.0, 6.0);
            let island_piece = Piece::pill(island).section(9.0, 10.0, 6.0);
            if neck > 0.01 {
                let a = vec2(island_dx, g.island_y + g.island_h * 0.5 - 6.0);
                let b = vec2(card_dx, card.min.y + 6.0);
                let pieces = [
                    island_piece,
                    card_piece,
                    Piece::capsule(a, b, 22.0 * neck).section(9.0, 10.0, 6.0),
                ];
                p.fill(
                    &Shape::Blob {
                        pieces: &pieces,
                        smooth: 4.0 + 22.0 * neck,
                    },
                    glass,
                );
            } else {
                for piece in [island_piece, card_piece] {
                    p.fill(
                        &Shape::Blob {
                            pieces: core::slice::from_ref(&piece),
                            smooth: 0.0,
                        },
                        glass,
                    );
                }
            }
        });
    }

    /// The foot arcs outside the lenses: fuel under the speed dial, tyre heat under the rev dial.
    fn draw_feet(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let (a0, sweep) = (deg(FOOT_START), deg(FOOT_SWEEP));
        let track = static_ink(roles.hairline, 0.2);
        let fill = static_ink(roles.ink_muted, 0.55);
        for c in [g.speed, g.rev] {
            p.fill(&Shape::arc(c, DIAL.foot_r, DIAL.foot_w, a0, sweep, Cap::Round), track);
        }
        if let Some(fuel) = self.fuel {
            if fuel > 0.01 {
                p.fill(
                    &Shape::arc(g.speed, DIAL.foot_r, DIAL.foot_w, a0, sweep * fuel, Cap::Round),
                    fill,
                );
            }
        }
        if let Some(t) = self.tyres {
            let hottest = t.iter().copied().max().unwrap_or(0) as f32;
            let f = ((hottest - TYRE_SCALE_C.0) / (TYRE_SCALE_C.1 - TYRE_SCALE_C.0)).clamp(0.0, 1.0);
            let ink = if hottest >= TYRE_HOT_C { roles.caution } else { fill };
            p.fill(
                &Shape::circle(Vec2::polar(g.rev, DIAL.foot_r, a0 + sweep * f), 6.0),
                ink,
            );
        }
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(CarplayIsland::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sig(rpm: f32) -> Signals {
        Signals {
            rpm,
            max_rpm: 8700.0,
            limiter_rpm: 8700.0,
            shift_rpm: 8400.0,
            ..Signals::default()
        }
    }

    #[test]
    fn island_spring_is_within_five_percent_after_0_339_s() {
        let mut s = Spring::new(ISLAND_SPRING, ISLAND_REST);
        let dt = 1.0 / 1000.0;
        let mut t = 0.0;
        let mut peak = ISLAND_REST;
        while t < 0.33885 - 1e-6 {
            s.update(ISLAND_FULL, dt);
            peak = peak.max(s.value());
            t += dt;
        }
        let left = (ISLAND_FULL - s.value()) / (ISLAND_FULL - ISLAND_REST);
        assert!((left - 0.05).abs() < 0.004, "left {left}");
        assert!(peak <= ISLAND_FULL, "no overshoot from rest");
    }

    #[test]
    fn seats_span_696_px_round_the_centre() {
        let span = Geom::seat_x(SEATS - 1) - Geom::seat_x(0);
        assert!((span - 696.0).abs() < 0.01, "span {span}");
        assert!((Geom::seat_offset(1) - 38.667).abs() < 0.01);
        assert!(
            Geom::seat_offset(5) + LAMP.x * 0.5 <= ISLAND_FULL,
            "the last lamp fits the full island"
        );
        assert!(
            Geom::seat_offset(1) + LAMP.x * 0.5 <= ISLAND_REST,
            "the centre lamps fit the rest pill"
        );
    }

    #[test]
    fn stages_follow_raw_rpm_with_release_hysteresis() {
        let stage1 = 0.8;
        let mut s = Stage::Rest;
        s = next_stage(s, &sig(6000.0), stage1);
        assert_eq!(s, Stage::Rest);
        // The build runs from 0.8 × 8400 = 6720 to 8400 in four quarters of 420 rpm.
        s = next_stage(s, &sig(7600.0), stage1);
        assert!(matches!(s, Stage::Build(3)), "{s:?}");
        s = next_stage(s, &sig(8000.0), stage1);
        assert!(matches!(s, Stage::Build(4)), "{s:?}");
        s = next_stage(s, &sig(8400.0), stage1);
        assert_eq!(s, Stage::Shift, "the shift lands on the crossing frame");
        s = next_stage(s, &sig(8350.0), stage1);
        assert_eq!(s, Stage::Shift, "held inside the release band");
        s = next_stage(s, &sig(8270.0), stage1);
        assert!(matches!(s, Stage::Build(_)), "released below the band: {s:?}");
        let lim = Signals {
            on_limiter: true,
            ..sig(8650.0)
        };
        assert_eq!(next_stage(s, &lim, stage1), Stage::Limiter);
        let top = Signals {
            no_shift_cue: true,
            ..sig(8500.0)
        };
        assert!(
            !next_stage(Stage::Rest, &top, stage1).over_shift(),
            "no shift cue in top gear (RL17)"
        );
    }

    #[test]
    fn holding_between_shift_and_limiter_never_shows_the_limiter() {
        let mut s = Stage::Rest;
        for _ in 0..240 {
            s = next_stage(s, &sig(8500.0), 0.8);
        }
        assert_eq!(s, Stage::Shift, "RL7");
    }

    #[test]
    fn layout_fits_the_cockpit_envelope() {
        let env = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
        let g = COCKPIT;
        for c in [g.speed, g.rev] {
            assert!(c.x - DIAL.foot_r - DIAL.foot_w >= env.min.x && c.x + DIAL.foot_r + DIAL.foot_w <= env.max.x);
            assert!(c.y - DIAL.lens_r >= env.min.y && c.y + DIAL.foot_r + DIAL.foot_w <= env.max.y);
        }
        assert!(g.island_y - g.island_h * 0.5 >= env.min.y);
        assert!(ISLAND_FULL + ISLAND_PX_PER_G * G_LIMIT <= env.max.x);
        assert!(g.logo.max.y <= env.max.y && g.card.max.y < g.logo.min.y);
    }

    #[test]
    fn grouped_rpm() {
        let mut b = StackStr::new();
        write_grouped(&mut b, 7950);
        assert_eq!(b.as_str(), "7,950");
        write_grouped(&mut b, 800);
        assert_eq!(b.as_str(), "800");
    }
}
