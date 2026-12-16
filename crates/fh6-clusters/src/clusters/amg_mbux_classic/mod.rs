//! AMG MBUX Classic (`ClusterTheme::AmgMbuxClassic`), catalog row 61. Supercar category,
//! Modern Digital 2027 family, cockpit.
//!
//! The Classic menu of the second-generation MBUX driver display on AMG cars, built to board
//! v3.3 (`D:\FH6\dashes\amg_mbux_classic\boards\v3_3\`, TJX's twin-gauge reference made better):
//! two round gauges on navy faces in satin-chrome lips (the Blender plates of
//! `assets/clusters/amg_mbux_classic/`), a speedometer on the left and a rev counter on the right
//! with a lit scale band, light-blade needles that leave an afterglow, the speed inside the
//! speedometer, the gear inside the rev counter, side arcs outside the lips (the hottest tyre on
//! the left, fuel on the right), a centre page with the car's own driven trail (or the menu while
//! parked) and a PRNDS strip.
//!
//! The rev limiter is built into the rev counter (rev-limiter law): its red sector from the live
//! shift rpm to the live limiter rpm across the tick zone is the one rev device. It builds up in
//! three steps (0.75, 0.85, 0.93 of the shift rpm), burns steady and hot at the shift point with
//! a warm pill under the gear, and only on the limiter does it strobe at 10 Hz (a 2 Hz breath with
//! reduced flash). Every stage reads `shift_rpm`, `limiter_rpm` and `on_limiter` from the shared
//! signals, never a constant of the dash's own.
//!
//! Housing off and AMG red by default (`amgMbux` palette while the palette is factory or family).
mod geom;

use crate::common::label::{logo_zone, LogoVariant};
use crate::common::lap::{lap_text, RaceFields};
use crate::common::{GearGlyph, VirtualLight};
use crate::housing;
use fh6_core::trail::{Point, WorldMapTrailBuffer};
use fh6_core::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::{
    vec2, Align, BlendMode, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gear, Gradient, Hysteresis, ImageId,
    ImagePaint, LayerOptions, Layout, Logo, Painter, Palette, PaletteSource, Rect, Shape, Signals, Smoothed, SpeedUnit,
    Spring, StackStr, Strobe, StrobeClock, Stroke, TextStyle, VAlign, Vec2, View,
};
use geom::*;
use std::fmt::Write as _;

/// The AMG MBUX dashes' own default palette (tokens `palettes.amgMbux`: AMG red).
const PALETTE_KEY: &str = "amgMbux";
/// Asset folder under `assets/`.
const DIR: &str = "clusters/amg_mbux_classic";
/// Cap heights: the board's SVG font sizes times the faces' cap height (about 0.7 em).
const CAP: f32 = 0.7;
/// Light of the parts that never move, as a share of the ink (OLED static cap 0.20, DESIGN_BAR §4):
/// numerals and labels (board `#787B82`), major ticks (`#767B84`), minor ticks (`#4A4E55`).
const STATIC_LABEL: f32 = 0.20;
const STATIC_TICK: f32 = 0.19;
const STATIC_MINOR: f32 = 0.07;
/// The page frame's procedural fallback (`#3A3E46`).
const STATIC_PAGE: f32 = 0.045;
/// The lit scale band (`#D6DAE2`) and the unlit side-arc track (`#1B2230`).
const LIT_BAND: f32 = 0.72;
const SIDE_TRACK: f32 = 0.018;
/// The dim scale band under the value (`#2A1218`) and the static red area of the tach (red at 0.5).
const DIM_BAND: f32 = 0.025;
const RED_AREA: f32 = 0.5;
/// The limiter's dark phase keeps this share of red (board `lim_off`: red at 0.10).
const LIMITER_OFF: f32 = 0.10;
/// A side arc turns amber above this fraction (tyre) or under this one (fuel).
const TYRE_HOT: f32 = 0.8;
const FUEL_LOW: f32 = 0.15;
/// A gap between frames longer than this (s) snaps the needles and the gear (a pause, the OSD).
const STALE_GAP: f32 = 0.09;
/// The page shows the menu after this long parked (s).
const PARKED_MENU: f32 = 2.0;
/// Under this speed (m/s) the car counts as parked.
const PARKED_MS: f32 = 0.5;
/// Points of the drawn trail (every few nodes of the 120-node buffer, oldest first).
const TRAIL_PTS: usize = 31;
/// The drawn trail goes in chunks of at most this many segments (long polylines cost GPU).
const TRAIL_CHUNK: usize = 8;
/// Standard gravity (m/s²), for the lateral G.
const G: f32 = 9.806_65;
/// The dead reckoning's floor speed for the turn rate (m/s) and its largest turn rate (rad/s).
const DR_MIN_V: f32 = 3.0;
const DR_MAX_RATE: f32 = 3.0;
/// The dead-reckoned position starts again from the origin past this distance (m).
const DR_REBASE: f32 = 50_000.0;
/// The ten digits, to measure the speed face's own tabular width.
const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
/// The menu's items (the real Classic menu's pages).
const MENU: [&str; 5] = ["Engine data", "Tyres", "G-force", "Trip", "Settings"];
/// The PRNDS strip.
const PRNDS: [&str; 5] = ["P", "R", "N", "D", "S"];

/// Faces resolved once (board: Saira for the speed, Saira Condensed for the gear and numerals,
/// Titillium Web for labels).
#[derive(Debug, Clone, Copy)]
struct Faces {
    speed: FontId,
    gear: FontId,
    numerals: FontId,
    label: FontId,
    label_bold: FontId,
    wide: FontId,
    /// The display role seen in `new()`: a different `input.fonts.display` is the user's font.
    role_display: FontId,
}

/// The Blender plates and the blade sprite (each optional: every look has a fallback).
#[derive(Debug, Clone, Copy, Default)]
struct Plates {
    speedo: Option<[ImageId; 3]>,
    tach: Option<[ImageId; 3]>,
    tyre: Option<[ImageId; 3]>,
    fuel: Option<[ImageId; 3]>,
    page: Option<[ImageId; 3]>,
    blade: Option<[ImageId; BLADE_KEYS]>,
}

impl Plates {
    fn load(setup: &mut Setup<'_>) -> Self {
        let mut load = |name: &str| -> Option<ImageId> {
            let path = setup.assets?.join(DIR).join(name);
            if !path.is_file() {
                return None;
            }
            match setup.images.load_file(setup.device, setup.queue, &path, None) {
                Ok(id) => Some(id),
                Err(e) => {
                    // The procedural look takes over; say why once, at start-up.
                    tracing::warn!("AmgMbuxClassic: {name} did not load ({e}); drawing without it");
                    None
                }
            }
        };
        let mut three = |stem: &str| -> Option<[ImageId; 3]> {
            Some([
                load(&format!("{stem}_0.png"))?,
                load(&format!("{stem}_1.png"))?,
                load(&format!("{stem}_2.png"))?,
            ])
        };
        let speedo = three("speedo");
        let tach = three("tach");
        let tyre = three("arc_tyre");
        let fuel = three("arc_fuel");
        let page = three("page");
        let mut blade = [None; BLADE_KEYS];
        for (k, slot) in blade.iter_mut().enumerate() {
            *slot = load(&format!("blade_{k}.png"));
        }
        let blade = match blade {
            [Some(a), Some(b), Some(c), Some(d), Some(e), Some(f), Some(g), Some(h)] => Some([a, b, c, d, e, f, g, h]),
            _ => None,
        };
        Self {
            speedo,
            tach,
            tyre,
            fuel,
            page,
            blade,
        }
    }
}

/// This frame's inks, from the palette's roles (no literal colours in `draw`).
#[derive(Debug, Clone, Copy, Default)]
struct Inks {
    red: Color,
    hot: Color,
    live: Color,
    label: Color,
    tick: Color,
    minor: Color,
    lit: Color,
    dim_band: Color,
    red_area: Color,
    track: Color,
    page: Color,
    amber: Color,
    warm: Color,
    lim_on: Color,
    core: Color,
    black: Color,
}

impl Inks {
    fn of(pal: &Palette) -> Self {
        let ink = pal.roles.ink;
        let red = pal.primary;
        Self {
            red,
            hot: red.lerp(ink, 0.30),
            live: ink,
            label: ink.intensity(STATIC_LABEL),
            tick: ink.intensity(STATIC_TICK),
            minor: ink.intensity(STATIC_MINOR),
            lit: ink.intensity(LIT_BAND),
            dim_band: red.intensity(DIM_BAND),
            red_area: red.intensity(RED_AREA),
            track: pal.secondary.intensity(SIDE_TRACK),
            page: ink.intensity(STATIC_PAGE),
            amber: pal.roles.caution,
            warm: ink.lerp(pal.roles.caution, 0.2),
            lim_on: ink.lerp(red, 0.12),
            core: ink.lerp(red, 0.15),
            black: pal.roles.oled_black,
        }
    }
}

/// What a side arc shows (board v3.3: the hottest tyre on the left, fuel on the right). When the
/// game does not send that data (free roam sends no tyre temperature and a tank that never
/// moves) the arc keeps its empty track and a dim label, as the board's rest state draws it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Side {
    label: &'static str,
    fill: f32,
    warn: bool,
    live: bool,
}

/// The centre page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    /// The car's own driven trail with distance and lap (or drive) time.
    #[default]
    Trail,
    /// The Classic menu, shown while parked.
    Menu,
}

/// The AMG MBUX Classic cluster.
#[derive(Debug, Clone)]
pub struct AmgMbuxClassic {
    faces: Faces,
    /// Numerals' face this frame (the user's font, else Saira Condensed).
    numeral_face: FontId,
    speed_face: FontId,
    /// The board face's tabular tracking (em), and this frame's (0 for the user's font).
    speed_tracking: f32,
    speed_tracking_now: f32,
    gear_face: FontId,
    plates: Plates,
    own_palette: Palette,
    palette: Palette,
    inks: Inks,
    sig: Signals,
    first: bool,
    light: VirtualLight,
    mph: bool,
    speed_end: f32,
    rev_end: f32,
    rev_minor: f32,
    rev_major: f32,
    /// Needle fractions of the scale, and their afterglow lags (board degrees).
    speed_needle: Spring,
    rpm_needle: Spring,
    speed_glow: f32,
    rpm_glow: f32,
    /// The rev device.
    stage: Stage,
    strobe: StrobeClock,
    reduced_flash: bool,
    sector: [f32; 2],
    speed_hyst: Hysteresis,
    speed_shown: i64,
    gear: GearGlyph,
    gear_now: Gear,
    sport: bool,
    left: Side,
    right: Side,
    left_fill: Smoothed<f32>,
    right_fill: Smoothed<f32>,
    /// The trail: the shared buffer, the points drawn (local px, oldest first) and the heading.
    trail: WorldMapTrailBuffer,
    /// The dead-reckoned path that feeds the trail: heading (rad) and position (m).
    dr_heading: f32,
    dr_pos: [f32; 2],
    trail_pts: [Vec2; TRAIL_PTS],
    trail_n: usize,
    trail_scale: Smoothed<f32>,
    page: Page,
    parked_for: f32,
    odometer_m: f32,
    drive_s: f32,
    distance: StackStr<12>,
    time: StackStr<12>,
    in_race: bool,
    logo: Logo,
    housing: bool,
    housing_check: f32,
}

impl AmgMbuxClassic {
    /// Builds the cluster: faces, palette and the optional Blender plates.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t = setup.tokens;
        let text = setup.fonts.role(FontRole::Text);
        let role_display = setup.fonts.role(FontRole::Display);
        let faces = Faces {
            speed: setup.fonts.find("Saira Condensed", 300, false).unwrap_or(role_display),
            gear: setup.fonts.find("Saira Condensed", 800, false).unwrap_or(role_display),
            numerals: setup.fonts.find("Saira Condensed", 600, false).unwrap_or(role_display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            label_bold: setup.fonts.find("Titillium Web", 700, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display,
        };
        // The board sets the speed in the face's own tabular figures (CSS tabular-nums), which are
        // narrower than the kit's 0.60 em cell: track the cell in to the face's widest digit.
        let probe = TextStyle::new(faces.speed, 10.0);
        let em = 10.0 / setup.fonts.cap_ratio(faces.speed).max(0.1);
        let widest = DIGITS
            .iter()
            .map(|d| setup.fonts.measure(d, &probe).width)
            .fold(0.0_f32, f32::max)
            / em;
        let speed_tracking = if widest > 0.0 {
            widest - fh6_kit::text::TABULAR_CELL_EM
        } else {
            0.0
        };
        let own_palette = Palette::family(t, PALETTE_KEY);
        let (minor, major) = rev_steps(rev_end(8_700.0));
        Self {
            faces,
            numeral_face: faces.numerals,
            speed_face: faces.speed,
            speed_tracking,
            speed_tracking_now: speed_tracking,
            gear_face: faces.gear,
            plates: Plates::load(setup),
            own_palette,
            palette: own_palette,
            inks: Inks::of(&own_palette),
            sig: Signals::default(),
            first: true,
            light: VirtualLight::new(t),
            mph: true,
            speed_end: speed_end(true),
            rev_end: rev_end(8_700.0),
            rev_minor: minor,
            rev_major: major,
            speed_needle: Spring::new(t.springs.needle, 0.0),
            rpm_needle: Spring::new(t.springs.needle, 0.0),
            speed_glow: A0,
            rpm_glow: A0,
            stage: Stage::Rest,
            strobe: StrobeClock::default(),
            reduced_flash: false,
            sector: [A0 + SWEEP, A0 + SWEEP],
            speed_hyst: Hysteresis::new(0.0, 0.6),
            speed_shown: 0,
            gear: GearGlyph::new(t),
            gear_now: Gear::Neutral,
            sport: false,
            left: Side {
                label: "TYRE",
                fill: 0.0,
                warn: false,
                live: false,
            },
            right: Side {
                label: "FUEL",
                fill: 0.0,
                warn: false,
                live: false,
            },
            left_fill: Smoothed::new(0.0, 0.25),
            right_fill: Smoothed::new(0.0, 0.25),
            trail: WorldMapTrailBuffer::new(),
            dr_heading: 0.0,
            dr_pos: [0.0; 2],
            trail_pts: [Vec2::ZERO; TRAIL_PTS],
            trail_n: 0,
            trail_scale: Smoothed::new(1.0, 0.5),
            page: Page::Trail,
            parked_for: 0.0,
            odometer_m: 0.0,
            drive_s: 0.0,
            distance: StackStr::new(),
            time: StackStr::new(),
            in_race: false,
            logo: Logo::default(),
            housing: false,
            housing_check: 0.0,
        }
    }

    /// The needles' board angles now.
    fn speed_angle(&self) -> f32 {
        A0 + SWEEP * self.speed_needle.value().clamp(0.0, 1.0)
    }

    fn rpm_angle(&self) -> f32 {
        A0 + SWEEP * self.rpm_needle.value().clamp(0.0, 1.0)
    }

    /// Moves the dead-reckoned car along its path: the heading turns at a_lat / v (the lateral G
    /// over the speed, both verified fields; positive G is to the right), the position moves at v.
    /// The packet's world position is not read: its offsets are not checked against the real game
    /// yet (AGENTS directive 1), and this path needs only what the dash already trusts.
    fn dead_reckon(&mut self, speed_ms: f32, g_lat: f32, dt: f32) {
        let v = if speed_ms.is_finite() { speed_ms.max(0.0) } else { 0.0 };
        if v < PARKED_MS || dt <= 0.0 {
            return;
        }
        let a = if g_lat.is_finite() { g_lat.clamp(-6.0, 6.0) * G } else { 0.0 };
        // Below walking pace the turn rate a / v blows up; hold it there.
        let rate = (a / v.max(DR_MIN_V)).clamp(-DR_MAX_RATE, DR_MAX_RATE);
        self.dr_heading = (self.dr_heading + rate * dt).rem_euclid(std::f32::consts::TAU);
        let (sin, cos) = self.dr_heading.sin_cos();
        self.dr_pos[0] += sin * v * dt;
        self.dr_pos[1] += cos * v * dt;
        // Keep f32 precise: move the origin back when the path wanders far (the trail is relative).
        if self.dr_pos[0].abs() > DR_REBASE || self.dr_pos[1].abs() > DR_REBASE {
            self.dr_pos = [0.0; 2];
            self.trail.reset();
        }
    }

    /// Rebuilds the trail's drawn points from the shared buffer: heading up, the car at
    /// [`TRAIL_HEAD`], scaled to fit the page's trail area.
    fn rebuild_trail(&mut self, dt: f32) {
        let n = self.trail.count();
        self.trail_n = 0;
        let Some(head) = n.checked_sub(1).and_then(|i| self.trail.node(i)) else {
            return;
        };
        // Heading from a node a few metres back (the buffer keeps nodes 2 m apart or more).
        let back = self.trail.node(n.saturating_sub(4)).unwrap_or(head);
        let (hx, hz) = (head.x - back.x, head.z - back.z);
        let len = (hx * hx + hz * hz).sqrt();
        let (fx, fz) = if len > 1e-3 { (hx / len, hz / len) } else { (0.0, 1.0) };
        // FH6's world is left-handed with Y up (MODEL until the real-game check): facing +Z,
        // +X is to the right, so the right vector is (fz, -fx).
        let (rx, rz) = (fz, -fx);
        let local = |p: Point| -> Vec2 {
            let (dx, dz) = (p.x - head.x, p.z - head.z);
            vec2(dx * rx + dz * rz, -(dx * fx + dz * fz))
        };
        // Fit: the farthest node sets the scale, eased so the trail never jumps.
        let mut far = 1.0_f32;
        for i in 0..n {
            if let Some(p) = self.trail.node(i) {
                let v = local(p);
                far = far.max(v.length());
            }
        }
        let room = (TRAIL_HEAD.y - TRAIL_AREA.max.y).abs().min(TRAIL_AREA.width() * 0.5);
        let target = (room / far).clamp(0.25, 2.0);
        let k = self.trail_scale.update(target, dt);
        let step = (n / (TRAIL_PTS - 1)).max(1);
        let mut i = 0;
        while i < n && self.trail_n < TRAIL_PTS - 1 {
            if let Some(p) = self.trail.node(i) {
                self.trail_pts[self.trail_n] = clamp_to(TRAIL_AREA, TRAIL_HEAD + local(p) * k);
                self.trail_n += 1;
            }
            i += step;
        }
        self.trail_pts[self.trail_n] = TRAIL_HEAD;
        self.trail_n += 1;
    }
}

/// Clamps `p` into `r`.
fn clamp_to(r: Rect, p: Vec2) -> Vec2 {
    vec2(p.x.clamp(r.min.x, r.max.x), p.y.clamp(r.min.y, r.max.y))
}

/// Tabular cells for `v`.
fn digits(v: i64) -> u8 {
    let mut n = v.unsigned_abs();
    let mut d = 1;
    while n >= 10 {
        n /= 10;
        d += 1;
    }
    d
}

impl Cluster for AmgMbuxClassic {
    fn update(&mut self, input: &FrameInput<'_>) {
        let raw_dt = if input.dt.is_finite() { input.dt.max(0.0) } else { 0.0 };
        let stale = raw_dt > STALE_GAP;
        let dt = raw_dt.min(0.05);
        let s = *input.signals;
        self.palette = match input.palette.source {
            PaletteSource::Factory | PaletteSource::Family => self.own_palette,
            PaletteSource::Custom | PaletteSource::Random(_) => *input.palette,
        };
        self.inks = Inks::of(&self.palette);
        // The user's font for the figures, else the board's faces.
        let user = input.fonts.display != self.faces.role_display;
        self.numeral_face = if user { input.fonts.display } else { self.faces.numerals };
        self.speed_face = if user { input.fonts.display } else { self.faces.speed };
        self.speed_tracking_now = if user { 0.0 } else { self.speed_tracking };
        self.gear_face = if user { input.fonts.display } else { self.faces.gear };
        self.reduced_flash = input.reduced_flash;

        // Scales: the speed in the user's unit, the revs from the car's limiter.
        self.mph = s.unit == SpeedUnit::Mph;
        self.speed_end = speed_end(self.mph);
        let limiter = if s.limiter_rpm > 0.0 { s.limiter_rpm } else { s.max_rpm };
        let end = rev_end(limiter);
        if (end - self.rev_end).abs() > 0.5 {
            self.rev_end = end;
            (self.rev_minor, self.rev_major) = rev_steps(end);
        }

        // Needles: the speed and the revs on the needle spring, with feed-forward on the revs.
        let speed_target = (s.speed.max(0.0) / self.speed_end).clamp(0.0, 1.0);
        let rpm_target = (s.rpm.max(0.0) / self.rev_end).clamp(0.0, 1.0);
        let rpm_rate = if s.rpm_rate.is_finite() {
            s.rpm_rate / self.rev_end
        } else {
            0.0
        };
        if self.first || stale {
            self.speed_needle.reset(speed_target);
            self.rpm_needle.reset(rpm_target);
        } else {
            self.speed_needle.update(speed_target, dt);
            self.rpm_needle
                .update_tracking(rpm_target, rpm_rate.clamp(-20.0, 20.0), dt);
        }
        let (sa, ra) = (self.speed_angle(), self.rpm_angle());
        if self.first || stale {
            self.speed_glow = sa;
            self.rpm_glow = ra;
        } else {
            self.speed_glow = afterglow(self.speed_glow, sa, dt);
            self.rpm_glow = afterglow(self.rpm_glow, ra, dt);
        }

        // The rev device: live shift and limiter from the shared signals.
        self.stage = stage(self.stage, s.rpm, s.shift_rpm, s.on_limiter, s.no_shift_cue);
        self.strobe.update(self.stage == Stage::Limiter, dt);
        let from = theta(s.shift_rpm.min(limiter), self.rev_end);
        let to = theta(limiter, self.rev_end);
        self.sector = [from.min(to - 1.5), to];
        if s.shift_rpm > 0.0 {
            let f = s.rpm / s.shift_rpm;
            if f >= STEPS[0] {
                self.sport = true;
            } else if f < SPORT_OFF {
                self.sport = false;
            }
        }

        // Readouts.
        self.speed_shown = self.speed_hyst.update(s.speed.clamp(0.0, 999.0));
        if s.gear != self.gear_now {
            if self.first || stale {
                self.gear.snap(s.gear);
            }
            self.gear_now = s.gear;
        }
        self.gear.update(s.gear, dt);

        // Side arcs: the hottest tyre and the fuel; an empty track when the game sends neither.
        let tm = input.telemetry;
        let tyre = tyre_fraction([tm.tire_temp_fl, tm.tire_temp_fr, tm.tire_temp_rl, tm.tire_temp_rr]);
        self.left = Side {
            label: "TYRE",
            fill: tyre.unwrap_or(0.0),
            warn: tyre.is_some_and(|f| f > TYRE_HOT),
            live: tyre.is_some(),
        };
        let fuel = fuel_fraction(tm.fuel);
        self.right = Side {
            label: "FUEL",
            fill: fuel.unwrap_or(0.0),
            warn: fuel.is_some_and(|f| f < FUEL_LOW),
            live: fuel.is_some(),
        };
        if self.first || stale {
            self.left_fill.reset(self.left.fill);
            self.right_fill.reset(self.right.fill);
        } else {
            self.left_fill.update(self.left.fill, dt);
            self.right_fill.update(self.right.fill, dt);
        }

        // The page: the trail while driving, the menu once parked.
        self.dead_reckon(s.speed_ms, s.g_lat, dt);
        self.trail.update(self.dr_pos[0], self.dr_pos[1]);
        self.rebuild_trail(dt);
        let parked = s.speed_ms.abs() < PARKED_MS;
        self.parked_for = if parked { self.parked_for + dt } else { 0.0 };
        self.page = if parked && (self.parked_for >= PARKED_MENU || self.first) {
            Page::Menu
        } else if !parked {
            Page::Trail
        } else {
            self.page
        };
        let race = RaceFields::read(tm);
        self.in_race = race.in_race();
        if !parked {
            self.odometer_m = (self.odometer_m + s.speed_ms.max(0.0) * dt).min(9.9e7);
            self.drive_s = (self.drive_s + dt).min(5_999.0);
        }
        let metres = if race.distance > 0.0 {
            race.distance
        } else {
            self.odometer_m
        };
        let per_unit = if self.mph { 1_609.344 } else { 1_000.0 };
        let tenths = ((metres.max(0.0) / per_unit) * 10.0).floor().min(99_999.0) as u32;
        self.distance.clear();
        // At most "9999.9": the buffer always holds it.
        let _ = write!(self.distance, "{}.{}", tenths / 10, tenths % 10);
        self.time = lap_text(if self.in_race { race.current_lap } else { self.drive_s }, 1);

        self.light.update(s.g_lat, dt);
        if *input.logo != self.logo {
            self.logo.clone_from(input.logo);
        }
        self.housing_check -= dt;
        if self.housing_check <= 0.0 || self.first {
            self.housing = housing::shown(input.config, ClusterTheme::AmgMbuxClassic);
            self.housing_check = 0.25;
        }
        self.sig = s;
        self.first = false;
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        p.save();
        if layout.view == View::Hood {
            // Hood is not a catalog view for this dash: fit the cockpit layout into its envelope.
            let cockpit = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
            let k = (layout.envelope.height() / cockpit.height()).min(layout.envelope.width() / cockpit.width());
            p.translate(layout.envelope.center());
            p.scale(k);
            p.translate(-cockpit.center());
        }
        let pal = self.palette;
        let ink = self.inks;
        let w = plate_weights(self.light.angle());
        if self.housing {
            let r = Rect::from_xywh(-712.0, -312.0, 1424.0, 544.0);
            p.fill(&Shape::round_rect(r, 36.0), ink.black.with_alpha(0.92));
        }
        // Hardware: the dial plates, the side-arc tubes and the page's glass edge.
        self.draw_dial_plate(p, SPEEDO, self.plates.speedo, w);
        self.draw_dial_plate(p, TACH, self.plates.tach, w);
        self.draw_side(
            p,
            SPEEDO,
            SIDE_LEFT,
            false,
            self.left,
            self.left_fill.value(),
            self.plates.tyre,
            ARC_LEFT_PLATE,
            w,
        );
        self.draw_side(
            p,
            TACH,
            SIDE_RIGHT,
            true,
            self.right,
            self.right_fill.value(),
            self.plates.fuel,
            ARC_RIGHT_PLATE,
            w,
        );
        self.draw_page(p, w);
        // The two scales.
        let (sa, ra) = (self.speed_angle(), self.rpm_angle());
        self.draw_scale(p, SPEEDO, sa, None);
        self.draw_ticks(p, SPEEDO, self.speed_end, SPEED_STEPS.0, SPEED_STEPS.1, 1.0);
        self.draw_scale(p, TACH, ra, Some(self.sector));
        self.draw_ticks(p, TACH, self.rev_end, self.rev_minor, self.rev_major, 1_000.0);
        self.draw_sector(p);
        // Needles with their afterglow, then the readouts.
        self.draw_needle(p, SPEEDO, sa, self.speed_glow);
        self.draw_needle(p, TACH, ra, self.rpm_glow);
        self.draw_readouts(p);
        self.draw_prnds(p);
        logo_zone(p, LOGO, &self.logo, self.faces.wide, LogoVariant::Full, &pal);
        p.restore();
    }

    fn animating(&self) -> bool {
        let speed_moving = !self
            .speed_needle
            .settled((self.sig.speed.max(0.0) / self.speed_end).clamp(0.0, 1.0), 1e-4);
        let rpm_moving = !self
            .rpm_needle
            .settled((self.sig.rpm.max(0.0) / self.rev_end).clamp(0.0, 1.0), 1e-4);
        let glowing =
            (self.speed_glow - self.speed_angle()).abs() > 0.05 || (self.rpm_glow - self.rpm_angle()).abs() > 0.05;
        speed_moving || rpm_moving || glowing || self.stage == Stage::Limiter || self.gear.animating()
    }
}

impl AmgMbuxClassic {
    /// A dial plate cross-faded by the virtual light, or its procedural fallback: the board's navy
    /// face gradient, a two-tone lip and the black inner keyline.
    fn draw_dial_plate(&self, p: &mut Painter<'_>, c: Vec2, plate: Option<[ImageId; 3]>, w: [f32; 3]) {
        let rect = Rect::from_center_size(c, Vec2::splat(DIAL_PLATE));
        if blend(p, plate, rect, w) {
            return;
        }
        let navy = self.palette.secondary;
        p.fill(
            &Shape::circle(c, R - 2.0),
            Gradient::radial(c, R - 2.0)
                .stop(0.0, navy.intensity(0.004))
                .stop(0.85, navy.intensity(0.012))
                .stop(1.0, navy.intensity(0.022)),
        );
        p.stroke(&Shape::circle(c, R + 8.0), self.inks.lip(c), Stroke::new(9.0));
        p.stroke(
            &Shape::circle(c, R - 7.0),
            self.inks.black.with_alpha(0.85),
            Stroke::new(3.0),
        );
    }

    /// The dim band, the static red area (tach), the lit band up to the value and its white lip.
    fn draw_scale(&self, p: &mut Painter<'_>, c: Vec2, value: f32, red: Option<[f32; 2]>) {
        let ink = self.inks;
        p.fill(&arc(c, BAND_R, BAND_W, A0, A0 + SWEEP), ink.dim_band);
        if let Some([a, b]) = red {
            p.fill(&arc(c, BAND_R, BAND_W, a, b), ink.red_area);
        }
        if value > A0 + 0.5 {
            p.fill(&arc(c, BAND_R, BAND_W, A0, value), ink.lit);
            p.fill(&arc(c, LIP_R, 2.0, A0, value), ink.live.intensity(0.7));
        }
    }

    /// Ticks (minor and major with a black keyline) and the numerals; `per` divides a value for
    /// its numeral (1,000 on the rev counter).
    fn draw_ticks(&self, p: &mut Painter<'_>, c: Vec2, end: f32, minor: f32, major: f32, per: f32) {
        let ink = self.inks;
        let count = (end / minor).round() as u32;
        let every = (major / minor).round().max(1.0) as u32;
        for i in 0..=count {
            if i % every == 0 {
                continue;
            }
            let d = theta(i as f32 * minor, end);
            p.fill(
                &Shape::line(polar(c, TICK_OUT, d), polar(c, TICK_MINOR_IN, d), 2.0),
                ink.minor,
            );
        }
        for i in (0..=count).step_by(every as usize) {
            let d = theta(i as f32 * minor, end);
            let (a, b) = (polar(c, TICK_OUT, d), polar(c, TICK_MAJOR_IN, d));
            p.fill(&Shape::line(a, b, 5.0), ink.black);
            p.fill(&Shape::line(a, b, 2.6), ink.tick);
        }
        let style = TextStyle::new(self.numeral_face, 26.0 * CAP)
            .paint(ink.label)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        for i in (0..=count).step_by(every as usize) {
            let v = i as f32 * minor;
            let d = theta(v, end);
            let n = (v / per).round() as i64;
            p.number(polar(c, NUMERAL_R, d), n, digits(n), &style, None);
        }
    }

    /// The rev device: the red sector across the tick zone, from the live shift rpm to the live
    /// limiter, in its four states; at the shift point and on the limiter, the warm gear pill.
    fn draw_sector(&self, p: &mut Painter<'_>) {
        let ink = self.inks;
        let [a, b] = self.sector;
        let (color, level) = match self.stage {
            Stage::Limiter => {
                if self.reduced_flash {
                    // A 2 Hz breath instead of the strobe.
                    (ink.lim_on, Strobe::breath(self.strobe.t()))
                } else if Strobe::LIMITER.lit(&self.strobe) {
                    (ink.lim_on, 1.0)
                } else {
                    (ink.red, LIMITER_OFF)
                }
            }
            Stage::Shift => (ink.hot, 1.0),
            other => (ink.red, other.level()),
        };
        p.fill(&arc(TACH, SECTOR_R, SECTOR_KEY_W, a - 0.3, b + 0.3), ink.black);
        let lit = matches!(self.stage, Stage::Shift | Stage::Limiter);
        if lit {
            p.layer(LayerOptions::bloom(), |p| {
                p.fill(&arc(TACH, SECTOR_R, SECTOR_W, a, b), color.intensity(level));
            });
            p.fill(&Shape::round_rect(PILL, 5.0), ink.warm);
        } else {
            p.fill(&arc(TACH, SECTOR_R, SECTOR_W, a, b), color.intensity(level));
        }
    }

    /// A light-blade needle at `angle` (board degrees) with its afterglow back to `glow`.
    fn draw_needle(&self, p: &mut Painter<'_>, c: Vec2, angle: f32, glow: f32) {
        let ink = self.inks;
        let gap = glow - angle;
        if gap.abs() > 0.4 {
            // The afterglow: a fan of fading ghosts across the ticks (τ 66.8 ms).
            for k in 1..=4 {
                let t = k as f32 / 5.0;
                let d = angle + gap * t;
                p.fill(
                    &Shape::line(polar(c, NEEDLE_IN, d), polar(c, NEEDLE_OUT, d), 3.0),
                    ink.red.intensity(0.45 * (1.0 - t)),
                );
            }
        }
        let (a, b) = (polar(c, NEEDLE_IN, angle), polar(c, NEEDLE_OUT, angle));
        p.fill(&Shape::line(a, b, 7.0), ink.black);
        if let Some(blade) = self.plates.blade {
            let turn = angle.to_radians();
            let w = blade_weights(self.light.angle() - turn);
            let rect = Rect {
                min: c + BLADE_FRAME.min,
                max: c + BLADE_FRAME.max,
            };
            p.scoped(|p| {
                p.rotate_about(turn, c);
                let mut first = true;
                for (image, weight) in blade.iter().zip(w) {
                    if weight <= 0.003 {
                        continue;
                    }
                    p.scoped(|p| {
                        if !first {
                            p.set_opacity(weight.min(1.0));
                        }
                        p.fill(&Shape::rect(rect), ImagePaint::new(*image, rect).tint(ink.red));
                    });
                    first = false;
                }
            });
        }
        p.layer(LayerOptions::bloom(), |p| {
            p.fill(&Shape::line(a, b, 3.2), ink.core);
        });
    }

    /// The speed and its unit in the speedometer, the gear and "x1000 / min" in the rev counter.
    fn draw_readouts(&self, p: &mut Painter<'_>) {
        let ink = self.inks;
        let speed = TextStyle::new(self.speed_face, 92.0 * CAP)
            .paint(ink.live)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular()
            .tracking(self.speed_tracking_now);
        p.number(
            SPEEDO + vec2(0.0, -6.0),
            self.speed_shown,
            digits(self.speed_shown),
            &speed,
            None,
        );
        let label = TextStyle::new(self.faces.label, 22.0 * CAP)
            .paint(ink.label)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(SPEEDO + vec2(0.0, 56.0), if self.mph { "mph" } else { "km/h" }, &label);
        self.gear
            .draw(p, TACH + vec2(0.0, -10.0), self.gear_face, 170.0 * CAP, ink.live);
        let small = TextStyle::new(self.faces.label, 18.0 * CAP)
            .paint(ink.label)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(TACH + vec2(0.0, 80.0), "x1000 / min", &small);
    }

    /// A side arc outside a lip: the rendered tube (or the board's track), the live fill from the
    /// bottom end, amber when it warns, and its label beyond the bottom tip.
    #[allow(clippy::too_many_arguments)]
    fn draw_side(
        &self,
        p: &mut Painter<'_>,
        c: Vec2,
        span: [f32; 2],
        right: bool,
        side: Side,
        fill: f32,
        plate: Option<[ImageId; 3]>,
        plate_rect: Rect,
        w: [f32; 3],
    ) {
        let ink = self.inks;
        let [d0, d1] = span;
        if !blend(p, plate, plate_rect, w) {
            p.fill(&arc(c, SIDE_R, SIDE_W, d0, d1), ink.track);
        }
        let f = fill.clamp(0.0, 1.0);
        if f > 0.01 {
            let (a, b) = if right {
                (d1 - (d1 - d0) * f, d1)
            } else {
                (d0, d0 + (d1 - d0) * f)
            };
            let color = if side.warn { ink.amber } else { ink.lit };
            p.fill(&arc(c, SIDE_R, SIDE_W, a, b), color);
        }
        let at = polar(c, SIDE_R + 2.0, if right { d1 + 12.0 } else { d0 - 12.0 });
        let style = TextStyle::new(self.faces.label, 18.0 * CAP)
            .paint(if side.warn {
                ink.amber
            } else if side.live {
                ink.label
            } else {
                ink.minor
            })
            .align(Align::Center, VAlign::CapMiddle);
        p.text(at, side.label, &style);
    }

    /// The centre page: its glass edge, the title, and the trail with its figures or the menu.
    fn draw_page(&self, p: &mut Painter<'_>, w: [f32; 3]) {
        let ink = self.inks;
        if !blend(p, self.plates.page, PAGE_PLATE, w) {
            p.stroke(&Shape::round_rect(PAGE, PAGE_R), ink.page, Stroke::new(2.0));
        }
        let title = TextStyle::new(self.faces.label_bold, 18.0 * CAP)
            .paint(ink.label)
            .align(Align::Center, VAlign::CapMiddle);
        let top = PAGE.min.y + 22.0;
        match self.page {
            Page::Trail => {
                p.text(vec2(0.0, top), "TRAIL", &title);
                self.draw_trail(p);
                let figure = TextStyle::new(self.numeral_face, 30.0 * CAP)
                    .paint(ink.live)
                    .align(Align::Center, VAlign::CapMiddle)
                    .tabular();
                let unit = TextStyle::new(self.faces.label, 12.0)
                    .paint(ink.label)
                    .align(Align::Center, VAlign::CapMiddle);
                p.text(vec2(FIGURES_X, -75.0), self.distance.as_str(), &figure);
                p.text(
                    vec2(FIGURES_X, -49.0),
                    if self.mph { "mi driven" } else { "km driven" },
                    &unit,
                );
                p.text(vec2(FIGURES_X, -5.0), self.time.as_str(), &figure);
                p.text(
                    vec2(FIGURES_X, 21.0),
                    if self.in_race { "lap time" } else { "drive time" },
                    &unit,
                );
            }
            Page::Menu => {
                p.text(vec2(0.0, top), "MENU", &title);
                for (i, item) in MENU.iter().enumerate() {
                    let y = -129.0 + 36.0 * i as f32;
                    let sel = i == 0;
                    if sel {
                        let r = Rect::from_xywh(PAGE.min.x + 14.0, y - 15.0, PAGE.width() - 28.0, 30.0);
                        p.fill(&Shape::round_rect(r, 8.0), ink.red.intensity(0.22));
                        p.stroke(&Shape::round_rect(r, 8.0), ink.red, Stroke::new(1.5));
                    }
                    let style = TextStyle::new(if sel { self.faces.label_bold } else { self.faces.label }, 22.0 * CAP)
                        .paint(if sel { ink.live } else { ink.label })
                        .align(Align::Center, VAlign::CapMiddle);
                    p.text(vec2(0.0, y), item, &style);
                }
            }
        }
    }

    /// The driven trail (a red halo under a live line, in chunks) and the heading arrow.
    fn draw_trail(&self, p: &mut Painter<'_>) {
        let ink = self.inks;
        let pts = &self.trail_pts[..self.trail_n.min(TRAIL_PTS)];
        if pts.len() >= 2 {
            for pass in 0..2 {
                let (width, color) = if pass == 0 {
                    (10.0, ink.red.intensity(0.35))
                } else {
                    (4.0, ink.live)
                };
                let mut start = 0;
                while start + 1 < pts.len() {
                    let end = (start + TRAIL_CHUNK).min(pts.len() - 1);
                    p.fill(
                        &Shape::Polyline {
                            points: &pts[start..=end],
                            width,
                            closed: false,
                        },
                        color,
                    );
                    start = end;
                }
            }
        }
        let tip = TRAIL_HEAD + vec2(0.0, -24.0);
        let arrow = [
            tip,
            TRAIL_HEAD + vec2(-14.0, 6.0),
            TRAIL_HEAD + vec2(0.0, -2.0),
            TRAIL_HEAD + vec2(14.0, 6.0),
        ];
        p.fill(&Shape::Polygon { points: &arrow }, ink.live);
    }

    /// The PRNDS strip: the selected letter large and live (S for the sport band of the revs).
    fn draw_prnds(&self, p: &mut Painter<'_>) {
        let ink = self.inks;
        let sel = match self.gear_now {
            Gear::Reverse => 1,
            Gear::Neutral => 2,
            Gear::Forward(_) => {
                if self.sport {
                    4
                } else {
                    3
                }
            }
        };
        for (i, l) in PRNDS.iter().enumerate() {
            let on = i == sel;
            let style = TextStyle::new(
                if on { self.gear_face } else { self.numeral_face },
                if on { 40.0 * CAP } else { 28.0 * CAP },
            )
            .paint(if on { ink.live } else { ink.label })
            .align(Align::Center, VAlign::CapMiddle);
            p.text(PRNDS_AT + vec2(PRNDS_PITCH * i as f32, 0.0), l, &style);
        }
    }
}

impl Inks {
    /// The fallback lip's paint round centre `c` (the board's two-tone lip gradient, from the ink).
    fn lip(&self, c: Vec2) -> Gradient {
        Gradient::linear(c + vec2(-R, -R), c + vec2(R, R))
            .stop(0.0, self.live.intensity(0.12))
            .stop(0.45, self.live.intensity(0.055))
            .stop(0.7, self.live.intensity(0.024))
            .stop(1.0, self.live.intensity(0.095))
    }
}

/// An arc between two board angles with butt caps.
fn arc(c: Vec2, r: f32, width: f32, from: f32, to: f32) -> Shape<'static> {
    Shape::arc(c, r, width, kit_angle(from), (to - from).to_radians(), Cap::Butt)
}

/// Draws a three-key plate at `rect` cross-faded by `w`; false when it is missing.
fn blend(p: &mut Painter<'_>, plate: Option<[ImageId; 3]>, rect: Rect, w: [f32; 3]) -> bool {
    let Some(set) = plate else {
        return false;
    };
    p.fill(&Shape::rect(rect), ImagePaint::new(set[0], rect));
    for (image, weight) in set.iter().zip(w).skip(1) {
        if weight > 0.003 {
            p.scoped(|p| {
                p.set_opacity(weight.min(1.0));
                p.set_blend(BlendMode::Normal);
                p.fill(&Shape::rect(rect), ImagePaint::new(*image, rect));
            });
        }
    }
    true
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(AmgMbuxClassic::new(setup))
}
