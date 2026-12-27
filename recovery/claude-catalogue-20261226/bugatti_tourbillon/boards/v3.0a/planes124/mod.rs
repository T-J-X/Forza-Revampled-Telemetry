//! Bugatti Tourbillon (`ClusterTheme::BugattiTourbillon`), catalog row 9: Hypercar, Classic
//! Analog family, cockpit only. A recreation of the Tourbillon's three-dial cluster in the hardware of
//! my film of it (Penpot page `07 · BugattiTourbillon`; RESEARCH.md §11 and §12; MEASURED.md).
//!
//! All metal is one Blender set, the film's own, taken in layers (`art.rs`, recipe
//! `tools/asset-forge/src/recipes/bugatti_tourbillon.rs`): the plate with the aluminium housing or, when
//! the driver takes that away, with a rim round each dial; the wheels; the cross and rings over them; the
//! hands and their cap. The light on the still parts swings with lateral G, and a part that turns keeps its
//! light where the lamps are. The printed scales, the ring's heat, the rubies' light and the window are
//! drawn over it.
//!
//! Zone table (local 4K px round the cockpit anchor (1920, 1835); the envelope is 1440 × 560
//! from (−720, −320)):
//!
//! | Zone | Part | Centre | Size | Holds |
//! |---|---|---|---|---|
//! | C | centre dial | (0, −76) | R 210 | ranks 1–3: speed on the black outer ring (ticks 0.705–0.762 R, raised numerals outside 0.786 R), revs on the raised ring (0.474–0.572 R), which heats up to the rev hand, its polished inner lip lit from 0 to the hand with only the passed figures bright, the red line at 0.478 R from the live shift rpm to the end of the scale, five wheels and four rubies round the hub, a small ruby above the ring, and the window at 6 o'clock (gear, speed, unit, the car's logo) |
//! | L | left dial | (−350, 64) | R 140 | rank 4: tyre temperatures (front and rear hands), boost, fuel on three sub-dials (R 57) |
//! | RT | right dial | (350, 64) | R 135 | rank 4: power (outer, 0.815–0.855 R) and torque (inner, 0.52–0.56 R), a wheel under each of its four rubies |
//!
//! Signature moments:
//! - **The heat and the limiter:** the steel rev ring takes the colours of tempered steel behind the
//!   rev hand, straw to blue at the shift point, and the movement's rubies light one by one into the
//!   shift. The red line brightens in three steps and lights full at the shift (`zone.rs`); the gear in
//!   the window stays white and steady, as on the car. On the limiter the whole ring holds one steady red, and
//!   only the line's last 28 px flash white (10 Hz on the shared strobe; rev-limiter spec RL4, RL13).
//! - **The retrograde drop:** on an upshift the rev hand falls back on its spring, and the wheel on its
//!   arbor runs back with it and drives the two at 12 and 6 o'clock the other way, 40 teeth to 30, their
//!   teeth a blur while they are fast (`train.rs`). The window shows the new gear. At a steady speed and at
//!   idle the movement stands still.
//!
//! Telemetry: rpm, the shift and limiter rpm, `on_limiter`, gear, speed and lateral G from
//! `Signals`; power and boost from the packet (verified fields); torque derived from power and
//! rpm (τ = P · 60 ÷ (2π n), the packet's own torque is unverified); the tyre temperatures and
//! fuel from the packet (not covered by the golden packets: the hands rest on their stops when
//! the game sends nothing).
mod art;
mod draw;
mod train;
mod zone;

use crate::common::face_light::{self, FaceLight};
use crate::common::hero_gear::HeroGear;
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use art::Art;
use fh6_core::theme::ClusterTheme;
use fh6_core::PowerUnit;
use fh6_kit::cluster::{Setup, MIN_LIMITER_RPM};
use fh6_kit::math::finite_or;
use fh6_kit::{
    vec2, Cluster, FontId, FontRole, FrameInput, Layout, Logo, LogoZone, Painter, Palette, Signals, Smoothed,
    SpeedUnit, Spring, SpringSpec, Tokens, Vec2, View,
};
use train::Train;
use zone::RedZone;

/// The centre dial: centre and radius (local px).
const C: Vec2 = Vec2 { x: 0.0, y: -76.0 };
const R: f32 = 210.0;
/// The left dial (tyre temperatures, boost, fuel).
const L: Vec2 = Vec2 { x: -350.0, y: 64.0 };
const LR: f32 = 140.0;
/// The right dial (power and torque).
const RT: Vec2 = Vec2 { x: 350.0, y: 64.0 };
const RTR: f32 = 135.0;
/// The left dial's sub-dials (tyre °C, boost, fuel) and their radius.
const SUBS: [Vec2; 3] = [
    Vec2 { x: -414.5, y: 30.2 },
    Vec2 { x: -289.6, y: 27.1 },
    Vec2 { x: -347.0, y: 135.7 },
];
const SUB_R: f32 = 57.0;
/// The window at 6 o'clock, the real car's lens (board v2.9c, reference 02; the plate has the same
/// opening): the straight top's y and its half width, the shoulders, and the round bottom's radius
/// about the dial's centre.
const WIN_TOP: f32 = 33.2;
const WIN_TOP_HALF: f32 = 91.0;
const WIN_SHOULDER: Vec2 = Vec2 { x: 115.8, y: 62.6 };
const WIN_ROUND: f32 = 180.0;
/// Points of the window's outline (the top edge's two ends, then the round bottom from right to
/// left), for the plate's procedural fallback.
const WIN_POINTS: usize = 26;
/// The red line's ring, the rev ring's polished inner bezel (board v2.9c).
const ZONE_RING: f32 = 0.468 * R;
/// The four rubies round the hub (radius as a share of R, angle), each where the real one sits, and
/// the share of the shift rpm from which it lights; then the small magenta one above the rev ring.
const RUBIES: [(f32, f32, f32); 4] = [
    (0.282, 0.0, 0.80),
    (0.335, 85.0, 0.86),
    (0.267, 180.0, 0.92),
    (0.342, 275.0, 0.97),
];
/// The train that turns the wheel under each of them: 0 the revs', 1 the speed's (`train.rs`).
const TRAIN_OF: [usize; 4] = [0, 1, 0, 1];
/// The right dial's four rubies stand this far from its centre (share of its radius).
const RUBY_RIGHT: f32 = 0.28;
const RUBY_TOP: (f32, f32, f32) = (0.644, 0.0, 0.98);

/// The rev hand's full sweep: from −135° (zero) over 270°.
const REV_START_DEG: f32 = -135.0;
const REV_SWEEP_DEG: f32 = 270.0;
/// The speed scale: from −135° over 270° (reference 02: one step of 50 km/h is 24.67°).
const SPEED_START_DEG: f32 = -135.0;
const SPEED_SWEEP_DEG: f32 = 270.0;
/// The speed scale's top in each unit: the real car's dials run to 550 km/h (numerals every 50)
/// and, on the MPH cluster (Bugatti's VP1 MPH plate, reference 12), to 360 mph (numerals every 30).
const SPEED_TOP_KMH: f32 = 550.0;
const SPEED_TOP_MPH: f32 = 360.0;
/// The power and torque scales: both from −135° over 270° (board v2.9c).
const POWER_START_DEG: f32 = -135.0;
const POWER_SWEEP_DEG: f32 = 270.0;
const TORQUE_START_DEG: f32 = -135.0;
const TORQUE_SWEEP_DEG: f32 = 270.0;
/// The tyre scale runs this far each side of 12 o'clock (the front) and of 6 o'clock (the rear).
const TYRE_HALF_SWEEP_DEG: f32 = 78.0;
/// The torque scale's top (N·m; printed ×100).
const TORQUE_TOP_NM: f32 = 1000.0;
/// The rev scale's top is the next thousand above the limiter, within these bounds (thousands).
const REV_TOP_MIN: u32 = 5;
const REV_TOP_MAX: u32 = 40;
/// The tyre dial reads 50 to 130 °C.
const TYRE_LOW_C: f32 = 50.0;
const TYRE_HIGH_C: f32 = 130.0;
/// The boost dial reads 0 to 2 bar.
const BOOST_TOP_BAR: f32 = 2.0;
const PSI_TO_BAR: f32 = 0.068_947_6;
/// Watts per mechanical horsepower and per kilowatt.
const W_PER_HP: f32 = 745.7;
const W_PER_KW: f32 = 1000.0;
/// Below this throttle the driver has lifted, and the power scale may re-range.
const RANGE_LIFT: f32 = 0.2;
/// Torque is derived at no lower engine speed than this (rpm), so a crawl never divides by ~0.
const TORQUE_MIN_RPM: f32 = 500.0;
/// The rev hand's feed-forward is off for this long after a gear change (s), so the retrograde drop
/// runs on the spring alone.
const SHIFT_LEAD_OFF_S: f32 = 0.15;
/// Power and torque are smoothed with this time constant (s) before their springs.
const POWER_TAU_S: f32 = 0.10;
/// At or above this fuel the tank is full (free roam never drains it): the fuel hand dims to the
/// static cap (DESIGN_BAR §4, OOP10).
const FUEL_FULL: f32 = 0.995;
/// A frame at least this long (s) follows a gap in the updates (a menu, a pause, the OSD): the
/// dash takes the car's state as it is.
const RESUME_DT: f32 = 0.09;

/// The faces this cluster sets (resolved once; a user display font replaces the numerals).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    dial: FontId,
    gear: FontId,
    speed: FontId,
    label: FontId,
    legend: FontId,
    wide: FontId,
    role_display: FontId,
}

/// The rev scale for a car: its top (thousands) and sweep per 1,000 rpm (degrees).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RevScale {
    pub(crate) top_k: u32,
    pub(crate) deg_per_k: f32,
}

impl RevScale {
    /// The scale for a limiter of `limiter_rpm`: to the next thousand above it.
    #[must_use]
    pub(crate) fn for_limiter(limiter_rpm: f32) -> Self {
        let lim = finite_or(limiter_rpm, 0.0).max(0.0);
        let thousands = (lim / 1000.0).floor().min(REV_TOP_MAX as f32) as u32;
        let top_k = thousands.saturating_add(1).clamp(REV_TOP_MIN, REV_TOP_MAX);
        Self {
            top_k,
            deg_per_k: REV_SWEEP_DEG / top_k as f32,
        }
    }

    /// The scale's top (rpm).
    #[must_use]
    pub(crate) fn top(&self) -> f32 {
        self.top_k as f32 * 1000.0
    }

    /// The angle (degrees clockwise from 12 o'clock) of `rpm`, clamped to the scale.
    #[must_use]
    pub(crate) fn angle(&self, rpm: f32) -> f32 {
        let rpm = finite_or(rpm, 0.0).clamp(0.0, self.top());
        REV_START_DEG + self.deg_per_k * rpm / 1000.0
    }

    /// Numerals every this many thousands, so two-digit numerals never run together.
    #[must_use]
    pub(crate) fn numeral_step(&self) -> u32 {
        match self.top_k {
            0..=12 => 1,
            13..=24 => 2,
            _ => 5,
        }
    }
}

/// A point `r` px from `c` at `deg` degrees clockwise from 12 o'clock.
#[must_use]
fn at(c: Vec2, r: f32, deg: f32) -> Vec2 {
    Vec2::polar(c, r, (deg - 90.0).to_radians())
}

/// The window's outline (local px).
fn window_outline() -> [Vec2; WIN_POINTS] {
    let a0 = (WIN_SHOULDER.y - C.y).atan2(WIN_SHOULDER.x);
    let a1 = core::f32::consts::PI - a0;
    let mut pts = [Vec2::ZERO; WIN_POINTS];
    pts[0] = vec2(-WIN_TOP_HALF, WIN_TOP);
    pts[1] = vec2(WIN_TOP_HALF, WIN_TOP);
    let n = WIN_POINTS - 2;
    for (i, slot) in pts.iter_mut().skip(2).enumerate() {
        *slot = Vec2::polar(C, WIN_ROUND, a0 + (a1 - a0) * i as f32 / (n - 1) as f32);
    }
    pts
}

/// Tyre temperature (°C) from the packet's value (Forza titles send Fahrenheit; the page states no
/// unit), as a fraction of the dial (0 at 50 °C, 1 at 130 °C).
#[must_use]
fn tyre_fraction(fahrenheit_pair: [f32; 2]) -> f32 {
    let f = (finite_or(fahrenheit_pair[0], 0.0) + finite_or(fahrenheit_pair[1], 0.0)) * 0.5;
    let c = (f - 32.0) * 5.0 / 9.0;
    ((c - TYRE_LOW_C) / (TYRE_HIGH_C - TYRE_LOW_C)).clamp(0.0, 1.0)
}

/// Engine torque (N·m) from power (W) and rpm: τ = P · 60 ÷ (2π n), with n floored at the idle
/// and [`TORQUE_MIN_RPM`]. Negative power (engine braking) reads 0.
#[must_use]
pub(crate) fn torque_nm(power_w: f32, rpm: f32, idle_rpm: f32) -> f32 {
    let p = finite_or(power_w, 0.0).max(0.0);
    let n = finite_or(rpm, 0.0).max(finite_or(idle_rpm, 0.0)).max(TORQUE_MIN_RPM);
    p * 60.0 / (core::f32::consts::TAU * n)
}

/// The power scale's top in the shown unit: 1,000, or 2,000 once the car has made more.
#[must_use]
fn power_top(peak: f32) -> f32 {
    if peak > 1000.0 {
        2000.0
    } else {
        1000.0
    }
}

/// The Bugatti Tourbillon cluster.
#[derive(Debug, Clone)]
pub struct BugattiTourbillon {
    faces: Faces,
    own_faces: Faces,
    art: Art,
    fresh: bool,
    sig: Signals,
    palette: Palette,
    view: View,
    /// How bright the still parts stand (the shared setting; hands, digits and lights never change).
    face: FaceLight,
    /// The three dials stand in their outside frame, not each in a rim of its own (the driver's choice).
    framed: bool,
    logo: Logo,
    /// The same logo set to show the brand only: the window places the driver's name itself.
    logo_brand: Logo,
    scale: RevScale,
    /// The rev hand (rpm) and the speed hand (display units).
    rev: Hand,
    /// The highest rpm since the limiter came on: the rev hand stands there while the engine bounces
    /// off it (0 off the limiter).
    limiter_peak: f32,
    speed_hand: Hand,
    speed: TabularSpeed,
    gear: HeroGear,
    zone: RedZone,
    /// The limiter light's own clock (s since it came on) and whether it was on last frame.
    strobe_t: f32,
    limiter_seen: bool,
    /// The wheels of the rev, the speed and the power hand.
    trains: [Train; 3],
    /// Power (shown unit), its learned peak and the printed scale top; torque (N·m).
    power: Smoothed<f32>,
    power_peak: f32,
    power_top: f32,
    torque: Smoothed<f32>,
    /// The satellite hands: power, torque, front and rear tyres, boost, fuel (dial fractions).
    sat: [Spring; 6],
    sat_target: [f32; 6],
    car: i32,
    /// The tank is full (fuel at or above [`FUEL_FULL`]): the fuel hand dims.
    fuel_full: bool,
    light: VirtualLight,
    window: [Vec2; WIN_POINTS],
}

impl BugattiTourbillon {
    /// Builds the cluster: faces, springs and the rendered hardware (every missing file has a
    /// procedural fallback).
    #[must_use]
    pub(crate) fn new(setup: &mut Setup<'_>) -> Self {
        let art = Art::load(setup);
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "classicAnalog");
        let display = setup.fonts.role(FontRole::Display);
        let dial_role = setup.fonts.role(FontRole::Dial);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            dial: setup
                .fonts
                .find("Barlow Semi Condensed", 600, false)
                .unwrap_or(dial_role),
            // The window's figures have the car's round ends (references 01, 02 and 09; the lettering plan of
            // 2026-12-23), in the condensed cut of the dials' own family.
            gear: setup.fonts.find("Barlow Condensed", 600, false).unwrap_or(display),
            speed: setup.fonts.find("Barlow Condensed", 600, false).unwrap_or(display),
            label: setup.fonts.find("Barlow Semi Condensed", 600, false).unwrap_or(text),
            legend: setup.fonts.find("Barlow Condensed", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        let sat_spec: SpringSpec = t.springs.default;
        Self {
            faces,
            own_faces: faces,
            art,
            fresh: true,
            sig: Signals::default(),
            palette,
            view: View::Cockpit,
            face: FaceLight::Real,
            framed: true,
            logo: Logo::default(),
            logo_brand: Logo::default(),
            scale: RevScale::for_limiter(0.0),
            rev: Hand::new(t.springs.needle),
            limiter_peak: 0.0,
            speed_hand: Hand::new(t.springs.needle),
            speed: TabularSpeed::new(),
            gear: HeroGear::new(t),
            zone: RedZone::new(&t.rev_stages),
            strobe_t: 0.0,
            limiter_seen: false,
            trains: [Train::default(); 3],
            power: Smoothed::new(0.0, POWER_TAU_S),
            power_peak: 0.0,
            power_top: 1000.0,
            torque: Smoothed::new(0.0, POWER_TAU_S),
            sat: [Spring::new(sat_spec, 0.0); 6],
            sat_target: [0.0; 6],
            car: i32::MIN,
            fuel_full: false,
            light: VirtualLight::new(t),
            window: window_outline(),
        }
    }

    /// The speed scale's top in the shown unit.
    fn speed_top(&self) -> f32 {
        match self.sig.unit {
            SpeedUnit::Kmh => SPEED_TOP_KMH,
            SpeedUnit::Mph => SPEED_TOP_MPH,
        }
    }

    /// The limiter rpm the scale runs to (the limiter, else the top of the rev range). The red
    /// zone and the rubies need a real limiter ([`Self::has_band`]).
    fn limiter_rpm(sig: &Signals) -> f32 {
        let lim = finite_or(sig.limiter_rpm, 0.0);
        if lim > 0.0 {
            lim
        } else {
            finite_or(sig.max_rpm, 0.0).max(0.0)
        }
    }

    /// True when the car has a shift point and a limiter of at least the kit's
    /// [`MIN_LIMITER_RPM`] (a packet with no engine data marks neither).
    fn has_band(sig: &Signals) -> bool {
        Self::limiter_rpm(sig) >= MIN_LIMITER_RPM && finite_or(sig.shift_rpm, 0.0) > 0.0
    }

    /// Picks up the user's display font (it replaces every numeral) or puts this dash's faces
    /// back when it is cleared.
    fn follow_fonts(&mut self, display: FontId) {
        if display == self.faces.role_display {
            return;
        }
        self.faces = if display == self.own_faces.role_display {
            self.own_faces
        } else {
            Faces {
                gear: display,
                speed: display,
                dial: display,
                role_display: display,
                ..self.own_faces
            }
        };
    }

    /// Power, torque and the satellite hands' targets.
    fn feed_satellites(&mut self, input: &FrameInput<'_>, snap: bool, dt: f32) {
        let tm = input.telemetry;
        let sig = &self.sig;
        if sig.car_ordinal != self.car {
            self.car = sig.car_ordinal;
            self.power_peak = 0.0;
            self.power_top = 1000.0;
        }
        let watts = finite_or(tm.power_watts, 0.0).max(0.0);
        let shown = match sig.power_unit {
            PowerUnit::Hp => watts / W_PER_HP,
            PowerUnit::Kw => watts / W_PER_KW,
        };
        let nm = torque_nm(watts, sig.rpm, sig.idle_rpm);
        if snap {
            self.power.reset(shown);
            self.torque.reset(nm);
        }
        let shown = self.power.update(shown, dt);
        let nm = self.torque.update(nm, dt);
        // The peak is learned only in a race (the OSD's dyno would teach it its own car), and the
        // printed top follows it only off the throttle, so the scale never re-ranges mid-pull.
        if sig.race_on {
            self.power_peak = self.power_peak.max(shown);
        }
        if snap || sig.throttle < RANGE_LIFT {
            self.power_top = power_top(self.power_peak);
        }
        let psi = finite_or(tm.boost_psi, 0.0);
        self.sat_target = [
            (shown / self.power_top).clamp(0.0, 1.0),
            (nm / TORQUE_TOP_NM).clamp(0.0, 1.0),
            tyre_fraction([tm.tire_temp_fl, tm.tire_temp_fr]),
            tyre_fraction([tm.tire_temp_rl, tm.tire_temp_rr]),
            (psi * PSI_TO_BAR / BOOST_TOP_BAR).clamp(0.0, 1.0),
            finite_or(tm.fuel, 0.0).clamp(0.0, 1.0),
        ];
        self.fuel_full = self.sat_target[5] >= FUEL_FULL;
        for (hand, target) in self.sat.iter_mut().zip(self.sat_target) {
            if snap {
                hand.reset(target);
            }
            hand.update(target, dt);
        }
    }

    /// The rev hand's angle on the dial (degrees).
    fn rev_deg(&self) -> f32 {
        self.scale.angle(self.rev.shown)
    }

    /// Where the light behind the rev hand ends (degrees): at the hand, and while the limiter look
    /// holds at the highest revs the engine reached there, so a bouncing engine moves the hand and
    /// not the light ([`Signals::light_rpm`], RL13).
    fn light_deg(&self) -> f32 {
        let hand = self.rev_deg();
        if self.sig.limiter_held {
            hand.max(self.scale.angle(finite_or(self.sig.light_rpm(), 0.0)))
        } else {
            hand
        }
    }

    /// The speed hand's angle on the dial (degrees).
    fn speed_deg(&self) -> f32 {
        let top = self.speed_top();
        SPEED_START_DEG + SPEED_SWEEP_DEG * finite_or(self.speed_hand.shown, 0.0).clamp(0.0, top) / top
    }

    /// The wheels follow their hands. While an engine bounces off its limiter the revs' own rest where the light
    /// does ([`Self::light_deg`]): following the hand, their teeth flickered eight times a second (RL13).
    fn feed_wheels(&mut self, snap: bool) {
        let revs = self.light_deg() - REV_START_DEG;
        let speed = self.speed_deg() - SPEED_START_DEG;
        let power = self.sat[0].value() * POWER_SWEEP_DEG;
        let [r, s, p] = &mut self.trains;
        r.follow(revs, train::CENTRE, snap);
        s.follow(speed, train::CENTRE, snap);
        p.follow(power, train::RIGHT, snap);
    }
}

impl Cluster for BugattiTourbillon {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = finite_or(input.dt, 0.0).max(0.0);
        let sig = *input.signals;
        let race_edge = sig.race_on != self.sig.race_on;
        let snap = self.fresh || race_edge || dt >= RESUME_DT;
        self.fresh = false;
        let unit_edge = sig.unit != self.sig.unit;
        self.sig = sig;
        self.palette = *input.palette;
        self.view = input.view;
        self.face = face_light::chosen(input.config, ClusterTheme::BugattiTourbillon);
        self.framed = crate::housing::shown(input.config, ClusterTheme::BugattiTourbillon);
        self.follow_fonts(input.fonts.display);
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
            self.logo_brand.clone_from(input.logo);
            self.logo_brand.zone = LogoZone::Brand;
        }

        // The rev scale runs to the next thousand above this car's limiter.
        self.scale = RevScale::for_limiter(Self::limiter_rpm(&sig));
        let rpm = finite_or(sig.rpm, 0.0).clamp(0.0, self.scale.top());
        if snap {
            self.rev.reset(rpm);
            self.gear.snap(sig.gear);
        } else {
            // Without RL20's pulse: the car's own figure holds on the limiter, and the end of the rev line is the only
            // thing that flashes (Lead · Design, 2026-12-22).
            self.gear.update(sig.gear, 0.0, dt);
        }
        // The rev hand: the raw rpm on the tokens' needle spring with its feed-forward (a geared
        // stepper that stops dead and flies back on an upshift).
        let rate = if self.gear.since_change() < SHIFT_LEAD_OFF_S {
            0.0
        } else {
            finite_or(sig.rpm_rate, 0.0)
        };
        // On the limiter the hand stands at the bounce's peak: following it, its tip flickered at 30 Hz.
        // A deeper bounce leaves the limiter, and the hand shows it; the light behind it stays ([`Self::light_deg`]).
        self.limiter_peak = held_peak(sig.on_limiter && !snap, self.limiter_peak, rpm);
        if self.limiter_peak > 0.0 {
            self.rev.follow(self.limiter_peak, 0.0, dt);
        } else {
            self.rev.follow(rpm, rate, dt);
        }

        // The red line: the shared split latch (the shift steady, only the limiter's light runs), on
        // that light's own clock from the frame it comes on.
        let limiter = sig.limiter_light_on(input.limiter_style);
        self.strobe_t = if limiter && self.limiter_seen {
            self.strobe_t + dt
        } else {
            0.0
        };
        self.zone
            .update(&sig, &self.palette, self.strobe_t, dt, input.limiter_style);

        self.speed.update(sig.speed);
        if snap || unit_edge {
            self.speed_hand.reset(finite_or(sig.speed, 0.0));
        }
        self.speed_hand.follow(finite_or(sig.speed, 0.0), 0.0, dt);
        self.feed_satellites(input, snap, dt);
        self.feed_wheels(snap || unit_edge);
        self.light.update(finite_or(sig.g_lat, 0.0), dt);
        self.limiter_seen = limiter;
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        p.save();
        if self.view == View::Hood {
            p.scale(draw::HOOD_SCALE);
        }
        self.draw_all(p);
        p.restore();
    }

    fn animating(&self) -> bool {
        let rpm = finite_or(self.sig.rpm, 0.0)
            .clamp(0.0, self.scale.top())
            .max(self.limiter_peak);
        self.zone.animating()
            || self.sig.limiter_held
            || self.gear.animating()
            || !self.rev.settled(rpm, 1.0)
            || !self.speed_hand.settled(finite_or(self.sig.speed, 0.0), 0.05)
            || self.sat.iter().zip(self.sat_target).any(|(s, t)| !s.settled(t, 0.002))
    }
}

/// A centre hand on its geared stepper: the tokens' needle spring, shown no further than the data, so the hand never
/// passes its value and comes back.
#[derive(Debug, Clone)]
struct Hand {
    spring: Spring,
    shown: f32,
}

impl Hand {
    fn new(spec: SpringSpec) -> Self {
        Self {
            spring: Spring::new(spec, 0.0),
            shown: 0.0,
        }
    }

    fn reset(&mut self, value: f32) {
        self.spring.reset(value);
        self.shown = value;
    }

    /// Moves toward `target`, which itself moves `rate` a second.
    fn follow(&mut self, target: f32, rate: f32, dt: f32) {
        self.spring.update_tracking(target, rate, dt);
        let (lo, hi) = (self.shown.min(target), self.shown.max(target));
        self.shown = finite_or(self.spring.value(), target).clamp(lo, hi);
    }

    fn settled(&self, target: f32, eps: f32) -> bool {
        self.spring.settled(target, eps) && (self.shown - target).abs() <= eps
    }
}

/// The rpm the rev hand stands at on the limiter: the highest since it came on, 0 off it.
fn held_peak(on_limiter: bool, peak: f32, rpm: f32) -> f32 {
    if on_limiter {
        peak.max(rpm)
    } else {
        0.0
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(BugattiTourbillon::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::{Color, Gear, LimiterStyle};

    #[test]
    fn the_rev_scale_runs_to_the_next_thousand_above_the_limiter() {
        assert_eq!(RevScale::for_limiter(9400.0).top_k, 10);
        assert_eq!(RevScale::for_limiter(10_000.0).top_k, 11);
        assert_eq!(RevScale::for_limiter(7050.0).top_k, 8);
        assert_eq!(RevScale::for_limiter(0.0).top_k, REV_TOP_MIN);
        assert_eq!(RevScale::for_limiter(f32::NAN).top_k, REV_TOP_MIN);
        assert_eq!(RevScale::for_limiter(40_000.0).top_k, REV_TOP_MAX);
        let s = RevScale::for_limiter(9400.0);
        assert!((s.angle(0.0) - REV_START_DEG).abs() < 1e-4);
        assert!((s.angle(s.top()) - (REV_START_DEG + 270.0)).abs() < 1e-3);
        assert!((s.angle(1e9) - s.angle(s.top())).abs() < 1e-4);
    }

    #[test]
    fn the_red_zone_follows_the_live_limiter_at_every_car() {
        // RL15/RL16: the zone runs from the live shift rpm to the live limiter and never sits on a
        // rounded scale end; its flashing tip fits inside the zone; the numerals keep their spacing.
        for lim in [
            4500.0_f32, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 18_000.0, 21_000.0, 24_500.0, 30_000.0, 39_500.0,
        ] {
            let s = RevScale::for_limiter(lim);
            assert!(s.top() > lim, "limiter {lim} on the scale end");
            let a = s.angle(lim);
            assert!(a < REV_START_DEG + 270.0 - 0.5, "limiter {lim} at the stop");
            for pct in [0.80_f32, 0.92, 0.97, 1.0] {
                let shift = lim * pct;
                let a0 = s.angle(shift);
                assert!(a0 <= a + 1e-3, "lim {lim} pct {pct}");
                assert!(zone::tip_deg(ZONE_RING) > 0.0 && zone::tip_deg(ZONE_RING) < 17.0);
            }
            // A figure whose middle lies near a tab's edge has a seam round it, one well on a tab or on the ring has none.
            for k in (0..=s.top_k).step_by(s.numeral_step() as usize) {
                let deg = s.angle(k as f32 * 1000.0);
                let off = (deg.abs().rem_euclid(90.0) - 45.0).abs().to_radians().sin() * draw::FIGURE_RING * R;
                match draw::over_tab_edge(deg, if k < 10 { 1 } else { 2 }) {
                    true => assert!(
                        (4.0..20.0).contains(&off),
                        "limiter {lim}: {k} has a seam, {off} px off a tab"
                    ),
                    false => assert!(
                        !(8.0..16.0).contains(&off),
                        "limiter {lim}: {k} crosses a tab's edge, {off} px"
                    ),
                }
            }
            // Numeral spacing along the figures' ring stays over 18 px.
            let spacing = (draw::FIGURE_RING * R) * (s.deg_per_k * s.numeral_step() as f32).to_radians();
            assert!(spacing > 18.0, "numerals {spacing} px apart at limiter {lim}");
        }
    }

    #[test]
    fn the_usual_scales_have_no_figure_across_a_tabs_edge() {
        for limiter in [5500.0, 8700.0, 9000.0, 11_500.0] {
            let s = RevScale::for_limiter(limiter);
            for k in (0..=s.top_k).step_by(s.numeral_step() as usize) {
                let deg = s.angle(k as f32 * 1000.0);
                assert!(
                    !draw::over_tab_edge(deg, if k < 10 { 1 } else { 2 }),
                    "limiter {limiter}: {k}"
                );
            }
        }
    }

    #[test]
    fn the_rev_hand_stands_still_on_the_limiter_and_drops_with_an_upshift() {
        let mut peak = 0.0;
        for rpm in [8900.0, 8760.0, 8890.0, 8770.0, 8900.0] {
            peak = held_peak(true, peak, rpm);
            assert_eq!(peak, 8900.0, "the hand followed the bounce at {rpm}");
        }
        assert_eq!(held_peak(false, peak, 6200.0), 0.0);
    }

    #[test]
    fn a_bounce_and_the_limiter_style_change_the_flashing_piece_only() {
        // RL13 and RL14 through the dash's own update: the piece follows the driver's limiter style, the line behind
        // it stays as at the shift, and the end of the light and the revs' wheels rest at the bounce's peak.
        let lights = |d: &BugattiTourbillon, pal: &Palette| {
            let piece = match d.zone.tip(pal) {
                zone::Tip::Hot(k) => Some(pal.roles.ink.fade(k)),
                zone::Tip::Zone | zone::Tip::Dark => None,
            };
            vec![piece, Some(Color::rgb_u32(0xFF_0000).fade(d.zone.level()))]
        };
        let (theme, make) = (ClusterTheme::BugattiTourbillon, BugattiTourbillon::new);
        crate::no_gpu::assert_follows_the_limiter_style(theme, make, lights);
        crate::no_gpu::assert_holds_through_a_bounce(theme, make, lights);
        crate::no_gpu::assert_rev_light_stays_through_a_bounce(theme, make, |d| {
            (d.light_deg() - REV_START_DEG) / 270.0
        });
        crate::no_gpu::assert_rev_light_stays_through_a_bounce(theme, make, |d| d.trains[0].hand_deg / 270.0);
    }

    /// The dash of a driver who took its outside frame away.
    struct Frameless(BugattiTourbillon);

    impl Cluster for Frameless {
        fn update(&mut self, input: &FrameInput<'_>) {
            let mut config = input.config.clone();
            crate::housing::set(&mut config, ClusterTheme::BugattiTourbillon, false);
            self.0.update(&FrameInput {
                config: &config,
                ..*input
            });
        }

        fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
            self.0.draw(p, layout);
        }
    }

    #[test]
    fn the_outside_frame_stays_until_the_driver_takes_it_away() {
        let (theme, style) = (ClusterTheme::BugattiTourbillon, LimiterStyle::Strobe);
        crate::no_gpu::drive_held(theme, BugattiTourbillon::new, style, |i, d, _| {
            assert!(d.framed, "frame {i}");
        });
        let bare = |setup: &mut Setup<'_>| Frameless(BugattiTourbillon::new(setup));
        crate::no_gpu::drive_held(theme, bare, style, |i, d, _| assert!(!d.0.framed, "frame {i}"));
    }

    #[test]
    fn the_gear_stays_white_and_steady_on_the_limiter() {
        // As on the car (Lead · Design, 2026-12-22): only the end of the rev line flashes.
        for style in [LimiterStyle::Strobe, LimiterStyle::Breath, LimiterStyle::Steady] {
            let (mut seen, mut last) = (0, Gear::Neutral);
            crate::no_gpu::drive_held(
                ClusterTheme::BugattiTourbillon,
                BugattiTourbillon::new,
                style,
                |i, d, _| {
                    seen += 1;
                    last = d.gear.gear();
                    assert_eq!(d.gear.pulsed(Color::WHITE), Color::WHITE, "{style}, frame {i}");
                },
            );
            assert!(seen > 60 && matches!(last, Gear::Forward(_)), "{seen} frames, {last:?}");
        }
    }

    #[test]
    fn a_limiter_under_the_kits_floor_marks_no_band() {
        // RL16 with the kit: a packet with no engine data (or under 1,000 rpm) shows no red zone
        // and no rubies.
        let mut sig = Signals {
            shift_rpm: 600.0,
            limiter_rpm: 800.0,
            ..Signals::default()
        };
        assert!(!BugattiTourbillon::has_band(&sig));
        sig.limiter_rpm = MIN_LIMITER_RPM;
        assert!(BugattiTourbillon::has_band(&sig));
        sig.shift_rpm = 0.0;
        assert!(!BugattiTourbillon::has_band(&sig));
        sig.shift_rpm = f32::NAN;
        sig.limiter_rpm = f32::INFINITY;
        assert!(!BugattiTourbillon::has_band(&sig));
        // No limiter in the packet: the top of the rev range stands in, as for the scale.
        sig.shift_rpm = 7000.0;
        sig.limiter_rpm = 0.0;
        sig.max_rpm = 7500.0;
        assert!(BugattiTourbillon::has_band(&sig));
    }

    #[test]
    fn numerals_step_by_one_two_then_five_thousand() {
        assert_eq!(RevScale::for_limiter(9400.0).numeral_step(), 1);
        assert_eq!(RevScale::for_limiter(18_000.0).numeral_step(), 2);
        assert_eq!(RevScale::for_limiter(30_000.0).numeral_step(), 5);
        assert_eq!(RevScale::for_limiter(f32::MAX).top_k, REV_TOP_MAX);
    }

    #[test]
    fn torque_is_derived_and_never_divides_by_zero() {
        // 1,000 kW at 6,000 rpm: 1,591.5 N·m.
        assert!((torque_nm(1.0e6, 6000.0, 800.0) - 1591.55).abs() < 0.1);
        assert!(torque_nm(1.0e6, 0.0, 0.0).is_finite());
        assert_eq!(torque_nm(-5.0e4, 3000.0, 800.0), 0.0);
        assert_eq!(torque_nm(f32::NAN, f32::NAN, f32::NAN), 0.0);
    }

    #[test]
    fn tyre_and_power_scales_clamp() {
        // 194 °F = 90 °C: the middle of the 50–130 °C dial.
        assert!((tyre_fraction([194.0, 194.0]) - 0.5).abs() < 1e-3);
        assert_eq!(tyre_fraction([0.0, 0.0]), 0.0);
        assert_eq!(tyre_fraction([f32::NAN, 1e9]), 1.0);
        assert_eq!(power_top(800.0), 1000.0);
        assert_eq!(power_top(1800.0), 2000.0);
    }

    #[test]
    fn the_window_outline_is_closed_and_inside_the_centre_dial() {
        let w = window_outline();
        for p in w {
            assert!(p.x.abs() <= WIN_SHOULDER.x + 3.0, "{p:?}");
            assert!(p.y >= WIN_TOP - 1e-3 && p.y <= C.y + WIN_ROUND + 1e-3, "{p:?}");
            assert!((p - C).length() <= R, "{p:?} outside the dial");
        }
    }

    #[test]
    fn a_centre_hand_never_passes_the_data() {
        let spec = Tokens::default().springs.needle;
        let mut hand = Hand::new(spec);
        hand.reset(3000.0);
        // A pull of 5,000 rpm a second, a stop, and an upshift that drops 2,400 rpm.
        let mut rpm = 3000.0_f32;
        for frame in 0..240 {
            let (rate, from) = (if frame < 120 { 5000.0 } else { 0.0 }, rpm);
            rpm += rate / 60.0;
            if frame == 180 {
                rpm -= 2400.0;
            }
            hand.follow(rpm, rate, 1.0 / 60.0);
            let (lo, hi) = (from.min(rpm).min(hand.shown), rpm.max(hand.shown));
            assert!(hand.shown <= hi && hand.shown >= lo);
            if frame < 180 {
                assert!(hand.shown <= rpm, "frame {frame}: {} over {rpm}", hand.shown);
            } else {
                assert!(hand.shown >= rpm, "frame {frame}: {} under {rpm}", hand.shown);
            }
        }
        assert!(hand.settled(rpm, 1.0));
    }

    #[test]
    fn the_wheels_in_mesh_turn_with_the_revs_and_the_others_clear_them() {
        // The tips of the arbor's wheel and of a side wheel, px from their middles (the film's `wheel40` and `wheel24`).
        let reach = 36.0 + 28.5;
        for (i, (r, _, _)) in RUBIES.iter().enumerate() {
            let meshes = r * R < reach;
            assert_eq!(meshes, i % 2 == 0, "ruby {i} stands {} px from the arbor", r * R);
            assert_eq!(TRAIN_OF[i] == 0, meshes, "wheel {i}");
        }
    }

    #[test]
    fn the_rubies_light_in_order() {
        let from = RUBIES.map(|r| r.2);
        assert!(from.windows(2).all(|f| f[0] < f[1]) && from[3] < RUBY_TOP.2);
        assert!(RUBY_TOP.2 + 0.02 <= 1.0, "every ruby is lit at the shift point");
    }

    #[test]
    fn every_zone_sits_inside_the_cockpit_envelope() {
        for (c, r) in [(C, R + 30.0), (L, LR + 22.0), (RT, RTR + 22.0)] {
            assert!(c.x - r >= -720.0 && c.x + r <= 720.0);
            assert!(c.y - r >= -320.0 && c.y + r <= 240.0, "{c:?} r {r}");
        }
    }
}
