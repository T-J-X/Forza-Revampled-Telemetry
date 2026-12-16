//! Bugatti Tourbillon (`ClusterTheme::BugattiTourbillon`), catalog row 9: Hypercar, Classic
//! Analog family, cockpit only. A recreation of the Tourbillon's three-dial cluster (board v2.8,
//! Penpot page `07 · BugattiTourbillon`; RESEARCH.md §11).
//!
//! The Blender movement plate (`art.rs`, recipe `tools/asset-forge/src/recipes/bugatti_tourbillon.rs`)
//! is drawn at full strength and cross-faded across its three key lights by lateral G; the
//! printed scales, the live hands, the visible gear train and the seven shift rubies are drawn on
//! top.
//!
//! Zone table (local 4K px round the cockpit anchor (1920, 1835); the envelope is 1440 × 560
//! from (−720, −320)):
//!
//! | Zone | Part | Centre | Size | Holds |
//! |---|---|---|---|---|
//! | C | centre dial | (0, −76) | R 210 | ranks 1–3: speed on the outer scale (0.70–0.78 R, numerals at 0.87 R), revs on the raised ring (ticks 0.60–0.66 R, numerals at 0.545 R), the red inlay and the seven rubies at 0.68–0.695 R from the live shift rpm to the limiter, the gear train inside 0.48 R (three wheels and the 40-tooth centre wheel), the fourth ruby at 9 o'clock (0.42 R) with the logo zone beside it, the window at 6 o'clock (gear and speed) |
//! | L | left dial | (−350, 64) | R 140 | rank 4: tyre temperatures (two white batons, the rear shorter), boost, fuel on three sub-dials (R 57) |
//! | RT | right dial | (350, 64) | R 135 | rank 4: power (outer, 0.80–0.92 R) and torque (inner, 0.50–0.57 R, numerals 2 to 10), a wheel under each of its four rubies |
//!
//! Signature moments:
//! - **The limiter:** only the seven rubies strobe (white-hot on, smoked off, 10 Hz on the shared
//!   strobe), the red inlay under them lights full and steady through the limiter, the window's
//!   rim holds a steady accent from the shift point, and the gear pulses at 2 Hz on the limiter
//!   (HeroGear; rev-limiter spec RL4, RL13, RL20; `jewels.rs`).
//! - **The retrograde drop:** on an upshift the rev hand falls back on its spring and every wheel,
//!   the pinion and the rack of its train run back with it at their ratios (`train.rs`), while
//!   the window shows the new gear. At idle the movement is still.
//!
//! Telemetry: rpm, the shift and limiter rpm, `on_limiter`, gear, speed and lateral G from
//! `Signals`; power and boost from the packet (verified fields); torque derived from power and
//! rpm (τ = P · 60 ÷ (2π n), the packet's own torque is unverified); the tyre temperatures and
//! fuel from the packet (not covered by the golden packets: the hands rest on their stops when
//! the game sends nothing).
mod art;
mod draw;
mod jewels;
mod train;

use crate::common::hero_gear::HeroGear;
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use art::Art;
use fh6_core::PowerUnit;
use fh6_kit::cluster::{Setup, MIN_LIMITER_RPM};
use fh6_kit::math::finite_or;
use fh6_kit::{
    vec2, Cluster, FontId, FontRole, FrameInput, Layout, Logo, LogoZone, Painter, Palette, Signals, Smoothed,
    SpeedUnit, Spring, SpringSpec, Tokens, Vec2, View,
};
use jewels::JewelRow;
use train::TrainAngles;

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
    Vec2 { x: -406.0, y: 16.4 },
    Vec2 { x: -291.2, y: 22.0 },
    Vec2 { x: -343.0, y: 131.2 },
];
const SUB_R: f32 = 57.0;
/// The window at 6 o'clock: top y, bottom y (before the sag), top width, side inset, the sag's
/// control point below the bottom.
const WIN_TOP: f32 = 43.7;
const WIN_BOTTOM: f32 = 97.7;
const WIN_W: f32 = 243.6;
const WIN_INSET: f32 = 18.0;
const WIN_SAG: f32 = 141.7;
/// Points of the window's outline (the top edge, the right side, the sagging bottom, the left
/// side), for the accent rim.
const WIN_POINTS: usize = 14;
/// The fourth ruby at 9 o'clock in its own setting (board v2.8, reference 04), as a share of R.
const JEWEL9_R: f32 = 0.42;
/// The logo zone beside it, between the ruby (its setting ends at x -80) and the centre wheel's
/// teeth (they reach x -47 on this row): centre and size (board v2.8b r3: 28 x 44 px, clear of
/// both by 2 px or more, so nothing turning ever covers the emblem; no recess or rim).
const LOGO_C: Vec2 = Vec2 { x: -63.0, y: -76.0 };
const LOGO_SIZE: Vec2 = Vec2 { x: 28.0, y: 44.0 };
/// The rubies' ring and the red inlay's ring.
const RUBY_RING: f32 = 0.68 * R;
const INLAY_RING: f32 = 0.695 * R;
/// The gear train: the three 24-tooth wheels sit 0.30 R from the hub at 12, 3 and 6 o'clock.
const WHEEL_ORBIT: f32 = 0.30 * R;
const WHEEL_AT_DEG: [f32; 3] = [0.0, 90.0, 180.0];
/// The pinion's offset from the 12 o'clock wheel (board v2.6: 1.5 and 0.55 wheel radii).
const PINION_OFFSET: Vec2 = Vec2 {
    x: 1.5 * train::WHEEL_PITCH_PX,
    y: 0.55 * train::WHEEL_PITCH_PX,
};
/// The rack's x from the hub (its teeth meet the 3 o'clock wheel).
const RACK_X: f32 = WHEEL_ORBIT + train::WHEEL_PITCH_PX + 1.3;
/// The centre wheel's tip radius (it meshes the three wheels).
const CENTRE_WHEEL_R: f32 = WHEEL_ORBIT - train::WHEEL_PITCH_PX - 1.0;
/// Rest phases of the wheels (degrees), so the three do not look stamped from one frame.
const WHEEL_PHASE: [f32; 3] = [0.0, 5.0, 11.0];
// The rack and the wheels stay inside the open face (0.48 R).
const _: () = assert!(RACK_X + 6.0 < 0.48 * R);
const _: () = assert!(WHEEL_ORBIT + train::WHEEL_PITCH_PX + 3.0 < 0.48 * R);
// The logo zone clears the centre wheel's teeth (pitch radius plus their 3 px tip, and 1 px) and
// the 9 o'clock ruby's setting (its radius is under 10 px), so nothing turning covers the emblem.
const _: () = assert!(LOGO_C.x + 0.5 * LOGO_SIZE.x <= -(CENTRE_WHEEL_R + 4.0));
const _: () = assert!(LOGO_C.x - 0.5 * LOGO_SIZE.x >= -(JEWEL9_R * R) + 10.0);

/// The rev hand's full sweep: from −135° (zero) over 270°.
const REV_START_DEG: f32 = -135.0;
/// The speed scale: from −131° over 262°.
const SPEED_START_DEG: f32 = -131.0;
const SPEED_SWEEP_DEG: f32 = 262.0;
/// The speed scale's top in each unit: the real car's dials run to 550 km/h (numerals every 50)
/// and, on the MPH cluster (Bugatti's VP1 MPH plate, reference 12), to 360 mph (numerals every 30).
const SPEED_TOP_KMH: f32 = 550.0;
const SPEED_TOP_MPH: f32 = 360.0;
/// The power scale: from −140° over 280°; torque from −120° over 240°.
const POWER_START_DEG: f32 = -140.0;
const POWER_SWEEP_DEG: f32 = 280.0;
const TORQUE_START_DEG: f32 = -120.0;
const TORQUE_SWEEP_DEG: f32 = 240.0;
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
            deg_per_k: train::HAND_SWEEP_DEG / top_k as f32,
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
    let half = WIN_W * 0.5;
    let mut pts = [Vec2::ZERO; WIN_POINTS];
    pts[0] = vec2(-half, WIN_TOP);
    pts[1] = vec2(half, WIN_TOP);
    // The bottom: a quadratic from the right side's foot to the left's, sagging through WIN_SAG.
    let a = vec2(half - WIN_INSET, WIN_BOTTOM);
    let b = vec2(-half + WIN_INSET, WIN_BOTTOM);
    let ctrl = vec2(0.0, WIN_SAG);
    let n = WIN_POINTS - 2;
    for (i, slot) in pts.iter_mut().skip(2).enumerate() {
        let t = i as f32 / (n - 1) as f32;
        let u = 1.0 - t;
        *slot = a * (u * u) + ctrl * (2.0 * u * t) + b * (t * t);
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
    logo: Logo,
    /// The same logo set to show the brand only: the 28 x 44 px zone beside the 9 o'clock ruby takes
    /// no name (board v2.8a: the driver's name goes on the 1 / 250 plate).
    logo_brand: Logo,
    scale: RevScale,
    /// The rev hand (rpm) and the speed hand (display units).
    rev: Spring,
    speed_hand: Spring,
    speed: TabularSpeed,
    gear: HeroGear,
    jewels: JewelRow,
    /// The limiter strobe's own clock (s since `on_limiter` came on) and last frame's flag.
    strobe_t: f32,
    limiter_seen: bool,
    /// The train this frame and whether each part's teeth blur (wheel, pinion, centre).
    train: TrainAngles,
    blur: [bool; 3],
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
    nano_cap: f32,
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
            gear: setup.fonts.find("Saira Condensed", 700, false).unwrap_or(display),
            // Bold, as the gear (board v2.8: the idle speed reads at 4.5:1 or more in the blur gate).
            speed: setup.fonts.find("Saira Condensed", 700, false).unwrap_or(display),
            label: setup.fonts.find("Barlow Semi Condensed", 600, false).unwrap_or(text),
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
            logo: Logo::default(),
            logo_brand: Logo::default(),
            scale: RevScale::for_limiter(0.0),
            rev: Spring::new(t.springs.needle, 0.0),
            speed_hand: Spring::new(t.springs.needle, 0.0),
            speed: TabularSpeed::new(),
            gear: HeroGear::new(t),
            jewels: JewelRow::new(&t.rev_stages),
            strobe_t: 0.0,
            limiter_seen: false,
            train: TrainAngles::default(),
            blur: [false; 3],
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
            nano_cap: t.type_scale.nano,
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

    /// The train from the rev hand, and which parts must blur this frame.
    fn feed_train(&mut self, snap: bool) {
        let hand_deg = self.scale.angle(self.rev.value()) - REV_START_DEG;
        let next = train::angles(hand_deg);
        self.blur = if snap {
            [false; 3]
        } else {
            [
                train::aliases(next.wheel - self.train.wheel, train::Z_WHEEL),
                train::aliases(next.pinion - self.train.pinion, train::Z_PINION),
                train::aliases(next.centre - self.train.centre, train::Z_CENTRE),
            ]
        };
        self.train = next;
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
            // RL20: the gear pulses at 2 Hz on the limiter (the shared HeroGear pulse).
            self.gear.update_on_limiter(sig.gear, sig.on_limiter, dt);
        }
        // The rev hand: the raw rpm on the tokens' needle spring with its feed-forward (a geared
        // stepper that stops dead and flies back on an upshift).
        let rate = if self.gear.since_change() < SHIFT_LEAD_OFF_S {
            0.0
        } else {
            finite_or(sig.rpm_rate, 0.0)
        };
        self.rev.update_tracking(rpm, rate, dt);
        self.feed_train(snap);

        // The rubies: the shared split latch (shift steady, only `on_limiter` strobes), on the
        // strobe's own clock from the frame the limiter comes on.
        self.strobe_t = if sig.on_limiter && self.limiter_seen {
            self.strobe_t + dt
        } else {
            0.0
        };
        self.jewels
            .update(&sig, &self.palette, self.strobe_t, dt, input.reduced_flash);

        self.speed.update(sig.speed);
        if snap || unit_edge {
            self.speed_hand.reset(finite_or(sig.speed, 0.0));
        }
        self.speed_hand.update(finite_or(sig.speed, 0.0), dt);
        self.feed_satellites(input, snap, dt);
        self.light.update(finite_or(sig.g_lat, 0.0), dt);
        self.limiter_seen = sig.on_limiter;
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
        let rpm = finite_or(self.sig.rpm, 0.0).clamp(0.0, self.scale.top());
        self.jewels.animating()
            || self.gear.animating()
            || !self.rev.settled(rpm, 1.0)
            || !self.speed_hand.settled(finite_or(self.sig.speed, 0.0), 0.05)
            || self.sat.iter().zip(self.sat_target).any(|(s, t)| !s.settled(t, 0.002))
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(BugattiTourbillon::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn the_red_zone_and_rubies_follow_the_live_limiter_at_every_car() {
        // RL15/RL16: the band runs from the live shift rpm to the live limiter and never sits on a
        // rounded scale end; the numerals keep their spacing.
        for lim in [
            4500.0_f32, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 18_000.0, 21_000.0, 24_500.0, 30_000.0, 39_500.0,
        ] {
            let s = RevScale::for_limiter(lim);
            assert!(s.top() > lim, "limiter {lim} on the scale end");
            let a = s.angle(lim);
            assert!(a < REV_START_DEG + 270.0 - 0.5, "limiter {lim} at the stop");
            for pct in [0.80_f32, 0.92, 0.97, 1.0] {
                let shift = lim * pct;
                let row = jewels::row_geometry(shift, lim, RUBY_RING, s.deg_per_k);
                // The last stone sits on the limiter; the first on the shift, or below it when
                // the band is narrower than the finest row.
                assert!((row.rpm[jewels::STONES - 1] - lim).abs() < 1e-2);
                assert!(row.rpm[0] <= shift + 1e-2 && row.rpm[0] >= 0.0);
                assert!(
                    row.chaton_r >= 0.48 * jewels::MIN_PITCH_PX - 1e-3,
                    "lim {lim} pct {pct}"
                );
                assert!(row.rpm.windows(2).all(|w| w[1] > w[0]));
            }
            // Numeral spacing along the ring at 0.545 R stays over 18 px.
            let spacing = (0.545 * R) * (s.deg_per_k * s.numeral_step() as f32).to_radians();
            assert!(spacing > 18.0, "numerals {spacing} px apart at limiter {lim}");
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
            assert!(p.x.abs() <= WIN_W * 0.5 + 1e-3);
            assert!(p.y >= WIN_TOP - 1e-3 && p.y <= WIN_SAG);
            assert!((p - C).length() <= R + 1.0, "{p:?} outside the dial");
        }
    }

    #[test]
    fn the_train_meshes_on_the_plate() {
        // The three wheels touch the centre wheel and the pinion touches the 12 o'clock wheel.
        assert!((WHEEL_ORBIT - CENTRE_WHEEL_R - train::WHEEL_PITCH_PX - 1.0).abs() < 1e-3);
        let gap = PINION_OFFSET.length();
        assert!(gap > train::WHEEL_PITCH_PX && gap < train::WHEEL_PITCH_PX + 14.0);
    }

    #[test]
    fn every_zone_sits_inside_the_cockpit_envelope() {
        for (c, r) in [(C, R + 30.0), (L, LR + 22.0), (RT, RTR + 22.0)] {
            assert!(c.x - r >= -720.0 && c.x + r <= 720.0);
            assert!(c.y - r >= -320.0 && c.y + r <= 240.0, "{c:?} r {r}");
        }
    }
}
