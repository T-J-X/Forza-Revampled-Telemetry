//! GT7 Cockpit Pro (`ClusterTheme::Gt7CockpitPro`), catalog row 55: Motorsport category, Modern
//! Digital 2027 family, cockpit. The cockpit sibling of `Gt7HoodPro` (Bonnet Line).
//!
//! Gran Turismo 7's race meter re-composed for the taller cockpit binnacle (`RESEARCH.md`): the
//! same parts and type as the hood dash, so pressing RB changes the camera and not the language,
//! with GT7's own arched rev strip (K4) bent into a shallow arch over the readout. The static
//! parts are one Blender plate (`hardware`, recipe `tools/asset-forge/src/recipes/gt7_cockpit_pro.rs`):
//! GT7's trapezoid pod as a forged-carbon face (this dash's ComfyUI texture), the arch's
//! black-glass carrier on a black-chrome plinth with 95 smoked LED lenses and a brushed-steel rim,
//! the steering rail, the pedal slots, the G puck's concave dish and the SLIDE lamp. The live
//! data is drawn on top. Board: Penpot page `07 · Gt7CockpitPro`, round 12.
//!
//! Zone table (board px, the 1440 × 560 envelope from its top-left; the numbers are in [`geom`]):
//!
//! | Zone | Element | Place | Rank |
//! |---|---|---|---|
//! | Rev arch | 95 radial LEDs on a circle r 1126 round (720, 1166), the rev scale and the shift lights in one: lit in ink up to the rpm (the whole arch is the car's limiter), red from GT7's warning stage, steady red with hot cores at the shift point; on the limiter GT7's pale red-pink, with the last two LEDs flashing white | x 96..1344, y 40..254 | 3 (1 from the shift point) |
//! | Rim | the arch's static brushed-steel lip | r 1087, 14 px | 5 |
//! | Shift marker | a small triangle outside the arch pointing in at the live shift point; the lenses past it are the red zone to the limiter | r 1130..1146 | 5 |
//! | Steering dot | a dot sliding on the rail over the crest | y 24, ±193 | 4 |
//! | Speed · gear | the tabular speed right-aligned to a divider on the centre line, the gear right of it | speed cap 79 ending at x 658; divider x 719; gear cap 120 from x 780 | 2 · 1 |
//! | Unit | `mph` / `km/h` under the speed | cap 24 at y 266 | 5 |
//! | Suggested gear | `Gt7HoodPro`'s red key tile naming the next gear at the shift point | 94 × 86 round (1032, 221) | 1 |
//! | Pod | GT7's trapezoid behind the readout: the plate's frosted Liquid Glass over forged carbon (TJX, 2026-12-09) | 330..1110 × 150..300 | 5 |
//! | Pedals | brake (left) and throttle (right) fills in the plate's slots, labels under them | 24 × 98 at x 218 and 1198, y 240 | 4 |
//! | G puck | the felt-force dot in the 1 g dish, the 0.5 g ring and axes; the total G beside it | (170, 440), r 64 | 4 |
//! | SLIDE lamp | amber ring and letters while the body slips | (1150, 440), r 32 | 4 |
//! | Power | the engine's power in the user's unit | right edge 1380, y 440 | 4 |
//! | Timer | the last finished 0–60 / 0–100 run (free roam; shy until one finishes) | (720, 367) | 5 |
//! | Logo zone | the car's logo, its brand or the custom name | 240 × 56 round (720, 504) | 5 |
//!
//! Signature moments:
//! - **The rev arch is the shift light** (`REV-LIMITER-SPEC.md`: GT7's own light bar, done
//!   better, never a row of lamps it lacks). The arch's LEDs fill in ink with the rpm, the whole
//!   arch being the car's limiter, and the marker shows the live shift point. From GT7's warning
//!   stage (93% of the shift point, `MinAlertRPM`) the whole lit run turns the `warning` red at
//!   once (a departure: GT7's strip is dark until its alert and fills red from the left, `RESEARCH.md`
//!   §1.3 D7), and its LEDs take a warm core, so the stage reads by brightness as well as hue. At
//!   the shift point the run holds steady at full red with hotter cores (the brightest it shows) and the red tile pops up naming the next gear. On the
//!   limiter the whole run turns GT7's pale red-pink and holds, also through a bounce, and the last
//!   two LEDs, dark until then, burn white: they alone flash, at 10 Hz, as the 2 Hz breath or not
//!   at all, in the driver's limiter style.
//! - **Gear change, the hand-over:** when the driver takes the suggested gear the tile brightens
//!   for one frame and slides into the gear, shrinking and fading over 100 ms (6 frames), while
//!   the new gear rises into place with the tokens' gear motion; the run falls back on the same
//!   frame. The same part and timing as `Gt7HoodPro`.
//! - **Light:** lateral G swings the virtual light, and the plate's three renders cross-fade with
//!   it, so the chamfers and lenses catch the light as the car turns.
//!
//! Telemetry is native: rpm, the shift point and the limiter, gear, speed, throttle, brake,
//! steer, acceleration (the G puck and the light), body slip from velocity (the slide lamp) and
//! power. The timer integrates the frame clock over the verified speed. The braking-suggestion
//! tint of GT7's pod, tyres, fuel, assists and lap data are not in the verified telemetry, so
//! they are left out or replaced (`RESEARCH.md` §5 and `HANDOVER.md`, departures).
mod geom;
mod hardware;

use crate::common::gball::GBall;
use crate::common::gt7;
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::race::draw_fixed;
use crate::common::shift::LimiterLamps;
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use fh6_kit::cluster::Setup;
use fh6_kit::{
    vec2, Align, Bloom, Cluster, Color, FontId, FontRole, FrameInput, Gear, Glow, Hysteresis, LayerOptions, Layout,
    LimiterStyle, Logo, Painter, Palette, PowerUnit, Rect, Shape, Signals, Smoothed, SpeedUnit, Spring, Stroke,
    TextStyle, Tokens, VAlign, Vec2, MIN_LIMITER_RPM,
};
use geom::{b, br, ARCH};
use hardware::Sprites;

/// Michroma's digits are 0.95 to 1.0 em wide and the kit's tabular cell is 0.60 em, so the
/// speed adds this much tracking (em) to hold them (as `Gt7HoodPro`).
const MICHROMA_TRACKING: f32 = 0.36;
/// The kit's tabular cell (em).
const TABULAR_CELL_EM: f32 = 0.6;
/// The lit run in ink: the share of the ink's light. At 0.21 (board r10's 52% as encoded alpha)
/// the cruise run read 2.4 to 2.9:1 at the blur gate, under the 3:1 a graphic needs and under
/// the logo (panel, HMI/UX); at 0.28 it measured 2.8:1 over the cockpit; at 0.32 it clears 3:1
/// and stays under the warning stage's light at the gate (0.16 against 0.21).
const RUN_LIGHT: f32 = 0.32;
const HEAD_LIGHT: f32 = 0.5;
/// The alert run: the `warning` red at full, the head too, with a warm core (below).
const ALERT_BODY: f32 = 1.0;
/// A lit LED's light inside its lens (radial, tangential inset): the plate's smoked lens keeps
/// its bevelled rim round the light, so a lit cell reads as an LED behind a lens and not as a
/// painted bar over it (AHP4: the full-size fill hid the lens rim).
const LIT_INSET: [f32; 2] = [2.0, 1.0];
/// A lit LED's core in the alert: its inset (radial, tangential), and how far it lifts the red
/// toward the ink: a warm core in the warning stage (so the stage is brighter than the ink run in
/// the luminance view, DGM8), a hot one from the shift point. An ink core at 0.9 left half a
/// pixel of red each side, so the shift run read white with a red fringe (panel, HMI/UX and the
/// design director); the core now keeps 1.5 px of red each side and stays red-hot.
const CORE_INSET: [f32; 2] = [5.0, 2.5];
const CORE_WARM: f32 = 0.25;
const CORE_HOT: f32 = 0.45;
/// The alert run's own bloom (the warning red is under the tokens' threshold).
const ALERT_BLOOM: Bloom = Bloom {
    threshold: 0.2,
    intensity: 0.3,
};
/// A gap in updates at least this long (s) ends in a snapped frame: the car's state is taken as
/// it is, so a re-show after the OSD or a pause does not replay a gear change or the tile's
/// hand-off. The host caps `dt` at 0.1 s (`fh6-app` `MAX_DT`), so this stays under it
/// (`BoschDdu`'s rule).
const RESUME_DT: f32 = 0.09;
/// The total G readout waits for this change (centi-g), so on the limiter, where the G falls
/// every frame, its digits step at most every few frames and do not flicker (DGM6).
const G_HOLD: f32 = 4.0;
/// The light of the halo's source under the alert run, a share of the red's: the same in every
/// alert state, so the halo never moves.
const HALO_LIGHT: f32 = 0.2;
/// The last lenses of the arch (94 and 95): dark up to the limiter, also at the shift point, then
/// white-hot. They are the one piece that flashes (RL13).
const LIMITER_LENSES: usize = 2;
/// A white lens inside its cell (radial, tangential inset): 28 x 8 of 30 x 9 px, a little more than
/// a red one, so the pair stands out 4.5:1 at a glance.
const HOT_INSET: [f32; 2] = [1.0, 0.5];
/// The soft edge of a white lens: sigma (px) and strength. It ends early enough that the pair and
/// its light stay inside 42 px (a test measures it).
const HOT_EDGE: (f32, f32) = (1.0, 0.5);
/// A lens's mean light while the limiter holds: 0.66 of its mean light at the shift point, 0.357,
/// which is 0.61 on the picture (Lead · Design, 2026-12-22). It falls off inside the lens (RL3), and
/// [`PALE_FALLOFF`] is the mean of that falloff over the lit lens, 26 x 7 px.
const PALE_LIGHT: f32 = 0.235;
const PALE_FALLOFF: f32 = 1.036;
/// The tokens' cap for static parts on black (relative luminance).
const STATIC_LUMA: f32 = 0.19;
/// The static rim and the shift marker (board r10: ink at 42% and 47%, about 0.133 and 0.17).
const RIM_LIGHT: f32 = 0.15;
const MARKER_LIGHT: f32 = 0.17;
/// The G puck's rings and axes.
const PUCK_RING_LIGHT: f32 = 0.02;
const PUCK_AXIS_LIGHT: f32 = 0.006;
/// The pedal fills and the side readouts (board: ink at 60% and 85%). The side readouts are
/// live data: at 0.69 the g readout measured 4.4:1 at the blur gate in drift braking, so 0.8.
const PEDAL_LIGHT: f32 = 0.32;
const SIDE_LIGHT: f32 = 0.8;
/// The steering dot's travel per unit of steer (−127 .. 127) and its smoothing.
const STEER_FULL: f32 = 127.0;
const STEER_TAU: f32 = 0.03;
/// The slide lamp: on at 8° of body slip and 8 m/s, off under 5°.
const SLIDE_ON_DEG: f32 = 8.0;
const SLIDE_OFF_DEG: f32 = 5.0;
const SLIDE_MIN_MS: f32 = 8.0;
/// The lamp's legend at rest: a dead-front ghost (relative luminance about 0.03).
const DEAD_FRONT: f32 = 0.035;
/// The tile names the next gear up to this one.
const TOP_GEAR: u8 = 10;
/// The hand-over: the tile folds in 100 ms, fades in 10 ms when the revs drop, pops 8% larger
/// and shrinks to 55% as it slides; the flash frame's white over the face.
const FOLD_S: f32 = 0.1;
const FADE_TAU: f32 = 0.01;
const POP: f32 = 0.08;
const HAND_SHRINK: f32 = 0.45;
const TILE_MARGIN: f32 = 10.0;
const FLASH_ALPHA: f32 = 0.4;
/// Black keylines round the readout (the cockpit is dark, so one hard ring).
const KEYLINE: f32 = 3.0;
const KEYLINE_ALPHA: f32 = 0.9;
const SPEED_WEIGHT: f32 = 0.3;
const LABEL_TRACKING: f32 = 0.0;
/// Power: watts per horsepower, and the change the readout waits for (display units).
const W_PER_HP: f32 = 745.699_9;
const POWER_HOLD: f32 = 3.0;
/// The timer: the runs (display units) and the speed under which a run starts again.
const RUNS_MPH: [(f32, &str); 2] = [(60.0, "0–60 mph"), (100.0, "0–100 mph")];
const RUNS_KMH: [(f32, &str); 2] = [(100.0, "0–100 km/h"), (200.0, "0–200 km/h")];
const RUN_START: f32 = 0.5;
/// A run is dropped when the speed falls this far under its best (display units).
const RUN_ABORT: f32 = 5.0;
/// The timer stops at 99.99 s.
const RUN_MAX_S: f32 = 99.99;
/// A run is dropped when the speed rises faster than 3 g: a rewind, a reset or a teleport moved
/// the car, not its engine (a 0–60 mph that short would read 0.9 s or less).
const RUN_MAX_RISE_MS2: f32 = 3.0 * 9.806_65;

/// The faces, resolved once in `new()`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    /// Speed digits (Michroma, the hood's).
    speed: FontId,
    /// Gear and the tile's digit (Orbitron 600).
    gear: FontId,
    /// Units, labels and side readouts (Inter, the nearest of the pack to the game's own).
    label: FontId,
    /// The logo zone's wordmark.
    wide: FontId,
    /// Extra tabular tracking (em) for the speed face; `None` for a user face.
    tracking: Option<f32>,
}

/// The rev arch: GT7's light bar in four states (`REV-LIMITER-SPEC.md` RL4): the ink run to
/// the rpm (rest), the whole run red from GT7's warning stage (build-up), the run steady red with
/// its hot cores at the shift point (shift, no strobe), and on the limiter the whole run in GT7's
/// pale red-pink, steady, with two white-hot lenses at its end, the only light that flashes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct RevArch {
    /// LEDs of the run lit this frame.
    lit: f32,
    /// From the warning stage the whole run is red.
    alert: bool,
    /// At the shift point the run is steady red with its cores lit, and the tile pops.
    over: bool,
    /// The limiter look: the pale run while it holds, and the light of the white lenses.
    lamps: LimiterLamps,
    /// The driver's limiter style; set before each update.
    style: LimiterStyle,
    /// Where the shift point sits on the arch (0..1), for the marker; `None` with no limiter.
    mark: Option<f32>,
}

impl RevArch {
    /// Advances one frame on the shared rev signals (`REV-LIMITER-SPEC.md` S1): the effective
    /// `shift_rpm` (never above the limiter's entry, so the limiter implies the shift), the
    /// `limiter_rpm` the whole arch spans and the shared limiter look ([`LimiterLamps`]). The
    /// build-up and shift states land on their crossing frames and release `hyst` rpm (tokens
    /// `revStages.hysteresisRpm`) under them. A bounce off the limiter changes nothing in the run.
    fn update(&mut self, sig: &Signals, palette: &Palette, hyst: f32, ticks: usize, dt: f32, fresh: bool) {
        let max = finite(sig.limiter_rpm);
        let known = max >= MIN_LIMITER_RPM;
        let rpm = finite(sig.rpm);
        let shift = finite(sig.shift_rpm);
        let h = if fresh { 0.0 } else { finite(hyst).max(0.0) };
        if known {
            self.lamps.update(sig, dt, self.style);
        } else {
            self.lamps = LimiterLamps::default();
        }
        let held = self.lamps.held();
        // RL17: with no gear to shift to (`no_shift_cue`) neither the warning stage nor the shift
        // state shows; the limiter still does.
        let cue = !sig.no_shift_cue;
        self.over = known && (held || (cue && rpm >= if self.over { shift - h } else { shift }));
        let stage = palette.stages[2] * shift;
        self.alert = known && (self.over || (cue && rpm >= if self.alert { stage - h } else { stage }));
        self.mark = known.then(|| (shift / max).clamp(0.0, 1.0));
        let run = ticks.saturating_sub(LIMITER_LENSES);
        // The run follows the data on its frame, up and down (closing line 7: no smoothing of our
        // own).
        self.lit = if !known {
            0.0
        } else if held {
            run as f32
        } else {
            lit_count(rpm, max, ticks).min(run) as f32
        };
    }

    /// LEDs of the run lit this frame (the white lenses are [`LimiterLamps::light`]'s).
    fn count(&self, ticks: usize) -> usize {
        let n = (self.lit + 0.5).floor();
        if n.is_finite() && n > 0.0 {
            (n as usize).min(ticks)
        } else {
            0
        }
    }

    /// The run's body and head colours: ink below the warning stage, then GT7's red, at full
    /// from the shift point (the brightest the arch shows), and its pale red-pink on the limiter.
    fn colors(&self, pal: &Palette) -> (Color, Color) {
        let red = pal.roles.warning;
        if self.lamps.held() {
            let pale = gt7::red_pink(PALE_LIGHT);
            (pale, pale)
        } else if self.alert {
            (red.intensity(ALERT_BODY), red)
        } else {
            (pal.roles.ink.intensity(RUN_LIGHT), pal.roles.ink.intensity(HEAD_LIGHT))
        }
    }

    /// The hot cores of the lit lenses: none in the ink run, and none on the limiter, where the
    /// lens's own light falls off from its middle and no white is in the run.
    fn core(&self, pal: &Palette) -> Option<Color> {
        let lift = if self.over { CORE_HOT } else { CORE_WARM };
        (self.alert && !self.lamps.held()).then(|| pal.roles.warning.lerp(pal.roles.ink, lift))
    }

    fn animating(&self) -> bool {
        self.lamps.held()
    }
}

/// The suggested-gear tile, `Gt7HoodPro`'s: it names the next gear at the shift point.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tile {
    digit: Option<u8>,
    level: f32,
    pop: Spring,
    fold: Option<f32>,
    flash: bool,
    armed: bool,
}

impl Tile {
    fn new(tokens: &Tokens) -> Self {
        Self {
            digit: None,
            level: 0.0,
            pop: Spring::new(tokens.springs.snap, 0.0),
            fold: None,
            flash: false,
            armed: true,
        }
    }

    /// Advances one frame: `changed` on the frame the gear changes, `over` past the shift point.
    fn update(&mut self, gear: Gear, changed: bool, over: bool, dt: f32) {
        self.flash = false;
        if changed {
            let took = self.level > 0.5 && matches!((gear, self.digit), (Gear::Forward(n), Some(d)) if n == d);
            self.armed = false;
            if took {
                self.fold = Some(0.0);
                self.flash = true;
            }
        }
        if !over {
            self.armed = true;
        }
        let target = match gear {
            Gear::Forward(n) if over && self.armed && n < TOP_GEAR => Some(n + 1),
            _ => None,
        };
        if let Some(d) = target {
            if self.digit.is_none() || self.level < 0.5 {
                self.pop.reset(1.0);
            }
            self.digit = Some(d);
            self.level = 1.0;
            self.fold = None;
            self.flash = false;
        } else if let Some(f) = self.fold {
            let f = if self.flash { f } else { f + dt / FOLD_S };
            if f >= 1.0 {
                self.fold = None;
                self.level = 0.0;
                self.digit = None;
            } else {
                self.fold = Some(f);
            }
        } else if self.level > 0.0 {
            let k = 1.0 - (-dt / FADE_TAU).exp();
            self.level -= self.level * k;
            if self.level < 0.01 {
                self.level = 0.0;
                self.digit = None;
            }
        }
        self.pop.update(0.0, dt);
    }

    fn shown(&self) -> bool {
        self.level > 0.0 || self.fold.is_some()
    }

    fn animating(&self) -> bool {
        self.fold.is_some() || (self.level > 0.0 && self.level < 1.0) || !self.pop.settled(0.0, 1e-3)
    }
}

/// The acceleration timer: the last finished run from a standstill (free roam's lap line).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct RunTimer {
    /// Seconds since the car left a standstill, while a run is on.
    t: Option<f32>,
    /// The best speed of this run, and the next run to finish.
    best: f32,
    /// The speed of the last frame, for the rise check.
    prev: f32,
    next: usize,
    /// The last finished run: its index and its time in hundredths.
    last: Option<(usize, i64)>,
}

impl RunTimer {
    /// Advances with the speed in display units; `max_rise` is the fastest rise a car makes, in
    /// display units per second.
    fn update(&mut self, speed: f32, runs: &[(f32, &str); 2], max_rise: f32, dt: f32) {
        let speed = finite(speed).max(0.0);
        let rise = speed - self.prev;
        self.prev = speed;
        if speed < RUN_START {
            *self = Self {
                last: self.last,
                prev: speed,
                ..Self::default()
            };
            self.t = Some(0.0);
            return;
        }
        let Some(t) = self.t else { return };
        if dt > 0.0 && rise > max_rise * dt {
            self.t = None;
            return;
        }
        let t = t + dt;
        self.best = self.best.max(speed);
        if speed < self.best - RUN_ABORT || t > RUN_MAX_S {
            self.t = None;
            return;
        }
        self.t = Some(t);
        while self.next < runs.len() && speed >= runs[self.next].0 {
            self.last = Some((self.next, (t * 100.0).round() as i64));
            self.next += 1;
        }
    }

    /// Forgets a run in progress (a change of unit).
    fn reset(&mut self) {
        *self = Self::default();
    }
}

/// The GT7 Cockpit Pro cluster.
#[derive(Debug, Clone)]
pub struct Gt7CockpitPro {
    faces: Faces,
    own: Faces,
    role_display: FontId,
    seen_display: FontId,
    sprites: Sprites,
    sig: Signals,
    fresh: bool,
    logo: Logo,
    light: VirtualLight,
    rev: RevArch,
    /// The tokens' release hysteresis for the rev states (rpm).
    hyst: f32,
    gear: HeroGear,
    speed: TabularSpeed,
    steer: Smoothed<f32>,
    steer_target: f32,
    g: GBall,
    power: Hysteresis,
    power_shown: i64,
    g_hold: Hysteresis,
    g_shown: i64,
    slide: bool,
    tile: Tile,
    timer: RunTimer,
    unit: SpeedUnit,
}

impl Gt7CockpitPro {
    /// Builds the cluster: faces, springs and the rendered hardware (procedural without it).
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let sprites = Sprites::load(setup);
        let t: &Tokens = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let wide = setup.fonts.role(FontRole::Wide);
        let (speed, tracking) = match setup.fonts.find("Michroma", 400, false) {
            Some(face) => (face, Some(MICHROMA_TRACKING)),
            None => (wide, None),
        };
        let faces = Faces {
            speed,
            gear: setup.fonts.find("Orbitron", 600, false).unwrap_or(display),
            label: setup.fonts.find("Inter", 500, false).unwrap_or(text),
            wide: setup.fonts.find("Michroma", 400, false).unwrap_or(wide),
            tracking,
        };
        Self {
            faces,
            own: faces,
            role_display: display,
            seen_display: display,
            sprites,
            sig: Signals::default(),
            fresh: true,
            logo: Logo::default(),
            light: VirtualLight::new(t),
            rev: RevArch::default(),
            hyst: t.rev_stages.hysteresis_rpm,
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            steer: Smoothed::new(0.0, STEER_TAU),
            steer_target: 0.0,
            g: GBall::new(t),
            power: Hysteresis::new(0.0, POWER_HOLD),
            power_shown: 0,
            g_hold: Hysteresis::new(0.0, G_HOLD),
            g_shown: 0,
            slide: false,
            tile: Tile::new(t),
            timer: RunTimer::default(),
            unit: SpeedUnit::Mph,
        }
    }
}

impl Cluster for Gt7CockpitPro {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let sig = *input.signals;
        self.sig = sig;
        let display = input.fonts.display;
        if display != self.seen_display {
            self.seen_display = display;
            self.faces = if display == self.role_display {
                self.own
            } else {
                Faces {
                    speed: display,
                    gear: display,
                    tracking: None,
                    ..self.own
                }
            };
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
        let fresh = self.fresh || dt >= RESUME_DT;

        self.rev.style = input.limiter_style;
        self.rev.update(&sig, input.palette, self.hyst, ARCH.ticks, dt, fresh);
        if fresh {
            self.gear.snap(sig.gear);
        }
        let shown = self.gear.gear();
        // The gear stands still on the limiter: the white lenses are the one light that flashes
        // (RL20).
        self.gear.update(sig.gear, 0.0, dt);
        let changed = !fresh && self.gear.gear() != shown;
        // No next gear to name in the top gear (RL17), also on the limiter.
        self.tile
            .update(sig.gear, changed, self.rev.over && !sig.no_shift_cue, dt);
        if fresh {
            self.tile.pop.reset(0.0);
        }
        self.speed.update(sig.speed);

        self.steer_target = (f32::from(input.telemetry.steer) / STEER_FULL).clamp(-1.0, 1.0);
        if fresh {
            self.steer.reset(self.steer_target);
        } else {
            self.steer.update(self.steer_target, dt);
        }
        self.g.update(&sig, if fresh { 1.0 } else { dt });
        let total = self.g.total_centi_g() as f32;
        if fresh {
            self.g_hold = Hysteresis::new(total, G_HOLD);
        }
        self.g_shown = self.g_hold.update(total);

        let watts = finite(input.telemetry.power_watts).max(0.0);
        let shown_power = match sig.power_unit {
            PowerUnit::Hp => watts / W_PER_HP,
            PowerUnit::Kw => watts / 1000.0,
        };
        self.power_shown = self.power.update(shown_power);

        let slip = finite(sig.slip_deg).abs();
        let moving = finite(sig.speed_ms);
        let forward = sig.gear != Gear::Reverse;
        self.slide = forward
            && if self.slide {
                slip > SLIDE_OFF_DEG && moving > SLIDE_MIN_MS * 0.75
            } else {
                slip >= SLIDE_ON_DEG && moving >= SLIDE_MIN_MS
            };

        if sig.unit != self.unit {
            self.unit = sig.unit;
            self.timer.reset();
        }
        self.timer.update(sig.speed, runs(sig.unit), max_rise(sig.unit), dt);

        self.light.update(sig.g_lat, dt);
        self.fresh = false;
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        let pal = *p.palette();
        let (k, off) = geom::fit(layout.envelope);
        p.scoped(|p| {
            p.translate(off);
            p.scale(k);
            let w = hardware::light_weights(self.light.angle());
            let plate = self.sprites.draw_plate(p, w);
            if !plate {
                hardware::fallback_plate(p, &pal);
            }
            self.draw_static(p, &pal, !plate);
            self.draw_arch(p, &pal);
            self.draw_steer(p, &pal);
            self.draw_pedals(p, &pal);
            self.draw_puck(p, &pal);
            self.draw_lamp(p, &pal);
            self.draw_power(p, &pal);
            self.draw_timer(p, &pal);
            self.draw_readout(p, &pal);
            self.draw_tile(p, &pal, w);
            logo_zone(p, br(geom::LOGO), &self.logo, self.faces.wide, LogoVariant::Full, &pal);
        });
    }

    fn animating(&self) -> bool {
        self.rev.animating()
            || self.gear.animating()
            || self.tile.animating()
            || self.g.animating()
            || (self.steer.value() - self.steer_target).abs() > 1e-3
    }
}

impl Gt7CockpitPro {
    /// The tabular tracking (em) of the speed face at `cap` (`Gt7HoodPro`'s rule).
    fn tracking(&self, p: &Painter<'_>, cap: f32) -> f32 {
        if let Some(t) = self.faces.tracking {
            return t;
        }
        let style = TextStyle::new(self.faces.speed, cap);
        let em = cap / p.fonts().cap_ratio(self.faces.speed).max(0.1);
        let widest = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]
            .iter()
            .map(|d| p.measure(d, &style).width)
            .filter(|w| w.is_finite())
            .fold(0.0, f32::max);
        (widest / em.max(1e-3) - TABULAR_CELL_EM).max(0.0)
    }

    /// The static print: the shift marker and the pod's outline, and the arch's rim when the
    /// plate (which carries it as a brushed-steel lip) is missing.
    fn draw_static(&self, p: &mut Painter<'_>, pal: &Palette, rim: bool) {
        let ink = pal.roles.ink;
        if rim {
            let half = geom::RIM_HALF_DEG.to_radians();
            p.fill(
                &Shape::arc(
                    b(ARCH.c),
                    geom::RIM_R,
                    geom::RIM_W,
                    -core::f32::consts::FRAC_PI_2 - half,
                    2.0 * half,
                    fh6_kit::Cap::Butt,
                ),
                static_ink(ink.intensity(RIM_LIGHT)),
            );
        }
        if let Some(f) = self.rev.mark {
            let m = marker_points(f);
            p.fill(&Shape::Polygon { points: &m }, static_ink(ink.intensity(MARKER_LIGHT)));
        }
        // The pod draws no outline of its own: the plate's frosted glass edge is its rim (a
        // uniform 1 px vector line read as a painted keyline, not glass; panel).
    }

    /// The lit LEDs over the plate's lenses: the run with its cores and its halo, then the white
    /// lenses at its end, outside the bloom layer so that nothing round them flashes (RL13).
    fn draw_arch(&self, p: &mut Painter<'_>, pal: &Palette) {
        self.draw_run(p, pal);
        let Some(white) = self.rev.lamps.white(pal) else { return };
        for i in ARCH.ticks.saturating_sub(LIMITER_LENSES)..ARCH.ticks {
            let lens = ARCH.lens(i, HOT_INSET);
            p.glow(&lens, white, Glow::new(HOT_EDGE.0, HOT_EDGE.1));
            p.fill(&lens, white);
        }
    }

    fn draw_run(&self, p: &mut Painter<'_>, pal: &Palette) {
        let n = self.rev.count(ARCH.ticks);
        if n == 0 {
            return;
        }
        let (body, head) = self.rev.colors(pal);
        let draw = |p: &mut Painter<'_>, body: Color, head: Color, core: Option<Color>| {
            for i in 0..n {
                p.fill(&ARCH.lens(i, LIT_INSET), if i + 1 == n { head } else { body });
            }
            if let Some(core) = core {
                for i in 0..n {
                    p.fill(&ARCH.lens(i, CORE_INSET), core);
                }
            }
        };
        if !self.rev.alert {
            draw(p, body, head, None);
            return;
        }
        let opts = LayerOptions {
            bloom: Some(ALERT_BLOOM),
            ..LayerOptions::default()
        };
        // The halo has one steady source in every alert state, and its tail ends inside the
        // envelope (V20).
        let source = pal.roles.warning.intensity(HALO_LIGHT);
        p.layer(opts, |p| draw(p, source, source, None));
        if self.rev.lamps.held() {
            let pale = body.intensity(1.0 / PALE_FALLOFF);
            for i in 0..n {
                let light = LimiterLamps::red_lens(pale, ARCH.lens_box(i, LIT_INSET));
                p.fill(&ARCH.lens(i, LIT_INSET), light);
            }
        } else {
            draw(p, body, head, self.rev.core(pal));
        }
    }

    /// The steering dot on its rail, with a black keyline.
    fn draw_steer(&self, p: &mut Painter<'_>, pal: &Palette) {
        let x = finite(self.steer.value()).clamp(-1.0, 1.0) * geom::DOT_TRAVEL;
        let c = b([geom::BOARD[2] * 0.5, geom::DOT_Y]) + vec2(x, 0.0);
        p.fill(
            &Shape::circle(c, geom::DOT_R + 2.5),
            pal.roles.oled_black.with_alpha(KEYLINE_ALPHA),
        );
        p.fill(&Shape::circle(c, geom::DOT_R), pal.primary_text);
    }

    /// The brake and throttle fills in the plate's slots, and their labels.
    fn draw_pedals(&self, p: &mut Painter<'_>, pal: &Palette) {
        let ink = pal.roles.ink.intensity(PEDAL_LIGHT);
        for (i, level) in [self.sig.brake, self.sig.throttle].into_iter().enumerate() {
            let r = br(geom::SLOTS[i]).inset(geom::FILL_INSET);
            let h = r.height() * finite(level).clamp(0.0, 1.0);
            if h >= 1.0 {
                let fill = Rect::from_points(vec2(r.min.x, r.max.y - h), r.max);
                p.fill(&Shape::round_rect(fill, 2.0), ink);
            }
        }
        let style = TextStyle::new(self.faces.label, geom::SLOT_LABEL_CAP)
            .paint(static_ink(pal.roles.ink))
            .tracking(LABEL_TRACKING)
            .align(Align::Center, VAlign::CapTop);
        for (i, label) in ["BRK", "THR"].into_iter().enumerate() {
            let s = geom::SLOTS[i];
            p.text(b([s[0] + s[2] * 0.5, geom::SLOT_LABEL_TOP]), label, &style);
        }
    }

    /// The G puck: the 0.5 g ring and the axes, the felt-force dot and the total G.
    fn draw_puck(&self, p: &mut Painter<'_>, pal: &Palette) {
        let c = b(geom::PUCK_C);
        let r = geom::PUCK_R;
        let ring = pal.roles.ink.intensity(PUCK_RING_LIGHT);
        p.stroke(&Shape::circle(c, r * 0.5), ring, Stroke::rim_px(1.5));
        let axis = pal.roles.ink.intensity(PUCK_AXIS_LIGHT);
        p.fill(&Shape::line(c - vec2(r, 0.0), c + vec2(r, 0.0), 1.0), axis);
        p.fill(&Shape::line(c - vec2(0.0, r), c + vec2(0.0, r), 1.0), axis);
        let ball = self.g.ball();
        let mut at = vec2(finite(ball.x), finite(ball.y)) * r;
        let len = at.length();
        let room = r - geom::G_DOT_R - 2.0;
        if len > room && len.is_finite() {
            at = at * (room / len);
        }
        p.fill(
            &Shape::circle(c + at, geom::G_DOT_R + 2.0),
            pal.roles.oled_black.with_alpha(KEYLINE_ALPHA),
        );
        p.fill(&Shape::circle(c + at, geom::G_DOT_R), pal.roles.ink);

        let plain = TextStyle::new(self.faces.label, geom::SIDE_CAP)
            .paint(pal.roles.ink.intensity(SIDE_LIGHT))
            .align(Align::Left, VAlign::CapMiddle);
        let style = plain.tabular();
        let pos = b([geom::G_TEXT_LEFT, geom::SIDE_Y]);
        let set = draw_fixed(p, pos, self.g_shown.clamp(0, 999), 2, &style);
        let unit = plain.paint(static_ink(pal.roles.ink));
        p.text(vec2(set.max.x + geom::SIDE_CAP * 0.3, pos.y), "g", &unit);
    }

    /// The SLIDE lamp: a dead-front legend at rest (a ghost of the letters, so the dome does not
    /// read as a lit push button), an amber ring and letters while the body slips.
    fn draw_lamp(&self, p: &mut Painter<'_>, pal: &Palette) {
        let c = b(geom::LAMP_C);
        let color = if self.slide {
            p.stroke(
                &Shape::circle(c, geom::LAMP_R - 1.5),
                pal.roles.caution,
                Stroke::rim_px(3.0),
            );
            pal.roles.caution
        } else {
            pal.roles.ink.intensity(DEAD_FRONT)
        };
        let style = TextStyle::new(self.faces.label, geom::LAMP_CAP)
            .paint(color)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(c, "SLIDE", &style);
    }

    /// The engine's power in the user's unit, right-aligned, held by 3 units.
    fn draw_power(&self, p: &mut Painter<'_>, pal: &Palette) {
        let unit = match self.sig.power_unit {
            PowerUnit::Hp => "hp",
            PowerUnit::Kw => "kW",
        };
        let style = TextStyle::new(self.faces.label, geom::SIDE_CAP)
            .paint(pal.roles.ink.intensity(SIDE_LIGHT))
            .align(Align::Right, VAlign::CapMiddle);
        let right = b([geom::POWER_RIGHT, geom::SIDE_Y]);
        let unit_style = style.paint(static_ink(pal.roles.ink));
        p.text(right, unit, &unit_style);
        let unit_w = finite(p.measure(unit, &unit_style).width);
        let num = style.tabular();
        let value = self.power_shown.clamp(0, 9999);
        p.number(
            right - vec2(unit_w + geom::SIDE_CAP * 0.3, 0.0),
            value,
            cells(value),
            &num,
            None,
        );
    }

    /// The last finished acceleration run, centred under the readout (shy until one finishes).
    fn draw_timer(&self, p: &mut Painter<'_>, pal: &Palette) {
        let Some((run, centi)) = self.timer.last else {
            return;
        };
        let label = runs(self.unit)[run.min(1)].1;
        let style = TextStyle::new(self.faces.label, geom::TIMER_CAP)
            .paint(static_ink(pal.roles.ink))
            .align(Align::Left, VAlign::CapMiddle);
        let num = style.tabular();
        let gap = geom::TIMER_CAP * 0.6;
        let mut buf = [0u8; crate::common::race::FIXED_BUF];
        let time = crate::common::race::format_fixed(centi.clamp(0, 9999), 2, &mut buf);
        let w_label = finite(p.measure(label, &style).width);
        let w_time = finite(p.measure(time, &num).width);
        let w_s = finite(p.measure("s", &style).width);
        let total = w_label + gap + w_time + gap * 0.4 + w_s;
        let c = b(geom::TIMER_C);
        let x = c.x - total * 0.5;
        p.text(vec2(x, c.y), label, &style);
        p.text(vec2(x + w_label + gap, c.y), time, &num);
        p.text(vec2(x + w_label + gap + w_time + gap * 0.4, c.y), "s", &style);
    }

    /// The speed, its unit, the divider and the gear, each glyph with a black keyline.
    fn draw_readout(&self, p: &mut Painter<'_>, pal: &Palette) {
        let black = pal.roles.oled_black.with_alpha(KEYLINE_ALPHA);
        let mut speed = TextStyle::new(self.faces.speed, geom::SPEED_CAP)
            .paint(pal.roles.ink)
            .tabular()
            .tracking(self.tracking(p, geom::SPEED_CAP))
            .align(Align::Right, VAlign::CapTop);
        speed.weight = SPEED_WEIGHT;
        let em = geom::SPEED_CAP / p.fonts().cap_ratio(speed.font).max(0.1);
        let bias = 0.5 * speed.tracking * em;
        let pos = b([geom::SPEED_RIGHT, geom::SPEED_TOP]) + vec2(bias, 0.0);
        let value = self.speed.value().clamp(0, 999);
        keyline(p, |p, d| {
            p.number(pos + d, value, geom::SPEED_CELLS, &speed.paint(black), None);
        });
        p.number(pos, value, geom::SPEED_CELLS, &speed, None);

        let ink = static_ink(pal.roles.ink);
        let unit = match self.sig.unit {
            SpeedUnit::Mph => "mph",
            SpeedUnit::Kmh => "km/h",
        };
        let unit_style = TextStyle::new(self.faces.label, geom::UNIT_CAP)
            .paint(ink)
            .tracking(LABEL_TRACKING)
            .align(Align::Right, VAlign::CapTop);
        // The unit sits on the pod's frosted glass, not on black: at the static cap it needs the
        // digits' keyline to keep 4.5:1 (3.4:1 without it on the plate v6 glass).
        let unit_at = b([geom::SPEED_RIGHT, geom::UNIT_TOP]);
        keyline(p, |p, d| {
            p.text(unit_at + d, unit, &unit_style.paint(black));
        });
        p.text(unit_at, unit, &unit_style);
        p.fill(&Shape::rect(br(geom::DIVIDER)), ink);

        let label = self.gear.gear().label();
        let color = match self.gear.gear() {
            Gear::Neutral => pal.roles.ink,
            _ => self.gear.color(pal),
        };
        let mut style = TextStyle::new(self.faces.gear, geom::GEAR_CAP)
            .paint(color)
            .align(Align::Left, VAlign::CapTop);
        let width = p.measure(label, &style).width;
        if width > geom::GEAR_MAX_W && width.is_finite() {
            style.cap = geom::GEAR_CAP * geom::GEAR_MAX_W / width;
        }
        let width = finite(width).min(geom::GEAR_MAX_W);
        let (dy, scale) = self.gear.entry();
        let center = b([geom::GEAR_LEFT, geom::GEAR_TOP]) + vec2(width * 0.5, geom::GEAR_CAP * 0.5);
        let at = vec2(-width * 0.5, -style.cap * 0.5);
        p.scoped(|p| {
            // The new gear rises inside the pod, never onto the black under it (frames 42-43).
            p.clip(br(geom::POD_BOUNDS), 0.0);
            p.translate(center + vec2(0.0, dy));
            p.scale(scale);
            let key = style.paint(black);
            keyline(p, |p, d| {
                p.text(at + d, label, &key);
            });
            p.text(at, label, &style);
        });
    }

    /// The suggested-gear tile: it pops up at the shift point with an up chevron over the next
    /// gear; taken, it brightens for a frame and slides into the gear (the hand-over).
    fn draw_tile(&self, p: &mut Painter<'_>, pal: &Palette, w: [f32; hardware::AZIMUTHS]) {
        let t = &self.tile;
        if !t.shown() {
            return;
        }
        let hand = t.fold.map_or(0.0, |f| {
            let f = f.clamp(0.0, 1.0);
            f * f * (3.0 - 2.0 * f)
        });
        let opacity = t.level.clamp(0.0, 1.0) * (1.0 - hand) * (1.0 - hand);
        if opacity <= 0.004 {
            return;
        }
        let pop = 1.0 + POP * finite(t.pop.value()).clamp(0.0, 1.0);
        let c = b(geom::TILE_C);
        p.scoped(|p| {
            p.set_opacity(opacity);
            p.translate(c + vec2(-geom::HAND_SLIDE * hand, 0.0));
            p.scale(pop * (1.0 - HAND_SHRINK * hand));
            p.translate(-c);
            p.layer(LayerOptions::bloom(), |p| {
                if !self.sprites.draw_tile(p, w) {
                    hardware::fallback_tile(p, pal);
                }
                if t.flash {
                    p.fill(
                        &Shape::round_rect(geom::tile_face(), geom::TILE_R),
                        pal.roles.ink.with_alpha(FLASH_ALPHA),
                    );
                }
                let Some(d) = t.digit else { return };
                let [apex, drop, half, stroke] = geom::TILE_CHEVRON;
                let arms = [
                    vec2(c.x - half, c.y + apex + drop),
                    vec2(c.x, c.y + apex),
                    vec2(c.x + half, c.y + apex + drop),
                ];
                p.fill(
                    &Shape::Polyline {
                        points: &arms,
                        width: stroke,
                        closed: false,
                    },
                    pal.roles.ink,
                );
                let label = Gear::Forward(d).label();
                let mut style = TextStyle::new(self.faces.gear, geom::TILE_CAP)
                    .paint(pal.roles.ink)
                    .align(Align::Center, VAlign::CapMiddle);
                let width = p.measure(label, &style).width;
                let room = geom::TILE_FACE[0] - 2.0 * TILE_MARGIN;
                if width > room && width.is_finite() {
                    style.cap = geom::TILE_CAP * room / width;
                }
                // The digit keeps the readout's black keyline over the red face (2.0:1 at the
                // gate without it; panel, HMI/UX).
                let at = vec2(c.x, c.y + geom::TILE_DIGIT_DY);
                let key = style.paint(pal.roles.oled_black.with_alpha(KEYLINE_ALPHA));
                keyline(p, |p, d| {
                    p.text(at + d, label, &key);
                });
                p.text(at, label, &style);
            });
        });
    }
}

/// Draws `f` at the eight offsets of a hard black keyline ring.
fn keyline(p: &mut Painter<'_>, mut f: impl FnMut(&mut Painter<'_>, Vec2)) {
    for i in 0..8 {
        let a = i as f32 * core::f32::consts::TAU / 8.0;
        f(p, vec2(a.cos(), a.sin()) * KEYLINE);
    }
}

/// The acceleration runs for a speed unit.
fn runs(unit: SpeedUnit) -> &'static [(f32, &'static str); 2] {
    match unit {
        SpeedUnit::Mph => &RUNS_MPH,
        SpeedUnit::Kmh => &RUNS_KMH,
    }
}

/// [`RUN_MAX_RISE_MS2`] in a speed unit per second.
fn max_rise(unit: SpeedUnit) -> f32 {
    let per_ms = match unit {
        SpeedUnit::Mph => 2.236_936,
        SpeedUnit::Kmh => 3.6,
    };
    RUN_MAX_RISE_MS2 * per_ms
}

/// The digit cells a non-negative readout needs (1 to 4).
fn cells(value: i64) -> u8 {
    match value {
        v if v >= 1000 => 4,
        v if v >= 100 => 3,
        v if v >= 10 => 2,
        _ => 1,
    }
}

/// `v`, or 0 when it is not a number, counted as a repair for the dash gates' G5.
fn finite(v: f32) -> f32 {
    fh6_kit::math::finite_or(v, 0.0)
}

/// LEDs lit for `rpm`: n = round(N × rpm ÷ max_rpm), the hood dash's rule: the whole arch is
/// the limiter, and the stretch past the marker is the red zone from the shift point to the
/// limiter (RL15). 0 when the limiter is unknown or not a number.
fn lit_count(rpm: f32, max_rpm: f32, ticks: usize) -> usize {
    let max = finite(max_rpm);
    if max < MIN_LIMITER_RPM {
        return 0;
    }
    let n = (ticks as f32 * finite(rpm).max(0.0) / max).round();
    if n.is_finite() {
        (n.max(0.0) as usize).min(ticks)
    } else {
        0
    }
}

/// The shift marker's three points (local px) at `f` (0..1) along the arch: the apex points in
/// at the edge where the run reaches the shift point.
fn marker_points(f: f32) -> [Vec2; 3] {
    let phi = -ARCH.half_deg + 2.0 * ARCH.half_deg * finite(f).clamp(0.0, 1.0);
    let at = |r: f32, d: f32| {
        let a = (phi + d).to_radians() - core::f32::consts::FRAC_PI_2;
        b(ARCH.c) + vec2(a.cos(), a.sin()) * r
    };
    let [apex, base] = geom::MARKER_R;
    [
        at(apex, 0.0),
        at(base, -geom::MARKER_HALF_DEG),
        at(base, geom::MARKER_HALF_DEG),
    ]
}

/// `ink` dimmed so that it shows at [`STATIC_LUMA`] on black, by its light (`Gt7HoodPro`).
fn static_ink(ink: Color) -> Color {
    let seen = ink.luminance() * ink.a.clamp(0.0, 1.0);
    if seen > STATIC_LUMA {
        ink.intensity(STATIC_LUMA / seen)
    } else {
        ink
    }
}

/// Torque from power and rpm (N·m): P × 60 / (2π × rpm), 0 below 1 rpm. `RESEARCH.md` §4's
/// fallback, kept for the power / torque pair at the right foot when torque is verified.
#[cfg(test)]
#[must_use]
fn torque_nm(power_w: f32, rpm: f32) -> f32 {
    let rpm = finite(rpm);
    if rpm < 1.0 {
        return 0.0;
    }
    finite(power_w) * 60.0 / (core::f32::consts::TAU * rpm)
}

/// Body slip β (degrees) from the car's lateral and forward velocity: atan2(v_x, v_z).
#[cfg(test)]
#[must_use]
fn body_slip_deg(v_x: f32, v_z: f32) -> f32 {
    finite(v_x).atan2(finite(v_z)).to_degrees()
}

/// Builds the cluster (the registry's constructor).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(Gt7CockpitPro::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::gt7::RunState;
    use crate::review::{LIMITER_RPM, STATES};
    use fh6_kit::{effective_shift_rpm, LimiterLatch, LIMITER_IN_PCT, LIMITER_OUT_PCT};

    fn palette() -> Palette {
        Palette::family(&Tokens::default(), "modernDigital")
    }

    const HYST: f32 = 120.0;
    const DT: f32 = 1.0 / 60.0;

    /// The arch fed as the host feeds it: the shared latch and the effective shift point.
    struct Rig {
        arch: RevArch,
        latch: LimiterLatch,
        fresh: bool,
        pal: Palette,
    }

    impl Rig {
        fn new() -> Self {
            Self {
                arch: RevArch::default(),
                latch: LimiterLatch::default(),
                fresh: true,
                pal: palette(),
            }
        }

        fn feed(&mut self, rpm: f32, max: f32, pct: f32) -> &RevArch {
            let shift = effective_shift_rpm(max, pct);
            let sig = Signals {
                rpm,
                max_rpm: max,
                limiter_rpm: max,
                on_limiter: self.latch.update(rpm, max),
                idle_rpm: 900.0,
                shift_rpm: shift,
                rpm_fraction: rpm / max.max(1.0),
                shift_fraction: rpm / shift.max(1.0),
                gear: Gear::Forward(4),
                ..Signals::default()
            };
            self.arch.update(&sig, &self.pal, HYST, 95, DT, self.fresh);
            self.fresh = false;
            &self.arch
        }

        fn at(&mut self, rpm: f32) -> &RevArch {
            self.feed(rpm, LIMITER_RPM, 0.97)
        }
    }

    #[test]
    fn the_lit_count_is_the_share_of_the_limiter() {
        // n = round(N × rpm ÷ limiter rpm): the hood dash's counts on the four review states.
        let ours: Vec<usize> = STATES.iter().map(|s| lit_count(s.rpm, LIMITER_RPM, 95)).collect();
        assert_eq!(ours, [10, 57, 95, 78]);
        assert_eq!(lit_count(5000.0, 0.0, 95), 0);
        assert_eq!(lit_count(f32::NAN, 8000.0, 95), 0);
        assert_eq!(lit_count(20_000.0, 8000.0, 95), 95);
    }

    #[test]
    fn four_states_land_on_their_crossing_frames_and_release_120_rpm_under() {
        let mut g = Rig::new();
        let shift = effective_shift_rpm(LIMITER_RPM, 0.97);
        let stage = g.pal.stages[2] * shift;
        let (lim_in, lim_out) = (LIMITER_IN_PCT * LIMITER_RPM, LIMITER_OUT_PCT * LIMITER_RPM);
        // Rest: the ink run.
        let r = g.at(5200.0);
        assert!(!r.alert && !r.over && !r.lamps.held() && r.count(95) == 57);
        // Build-up: red on the frame the warning stage is crossed.
        assert!(!g.at(stage - 1.0).alert);
        let r = g.at(stage + 0.5);
        assert!(r.alert && !r.over);
        // Shift: on its frame, steady (RL5, RL9).
        let red = g.pal.roles.warning;
        let r = g.at(shift + 0.5);
        assert!(r.over && !r.lamps.held() && r.lamps.light() == 0.0);
        // Two seconds between the shift point and the limiter never give the limiter look (RL7):
        // the red run stops short of the last two lenses, which stay dark.
        for _ in 0..120 {
            let r = g.at(lim_in - 1.0);
            assert!(r.over && !r.lamps.held() && r.lamps.light() == 0.0 && r.count(95) == 93);
        }
        assert_eq!(g.arch.colors(&g.pal), (red, red));
        // Limiter: on its frame the whole run and the white lenses, lit first (RL9).
        let r = g.at(lim_in + 0.5);
        assert!(r.lamps.held() && r.count(95) == 93 && r.lamps.light() == 1.0);
        // The bounce holds the latch; under 97.5% it lets go and the shift stays.
        assert!(g.at(lim_out + 5.0).lamps.held());
        let r = g.at(lim_out - 5.0);
        assert!(!r.lamps.held() && r.over && r.lamps.light() == 0.0);
        // 50 rpm under the shift point keeps it; 130 under lets go (RL10).
        assert!(g.at(shift - 50.0).over);
        let r = g.at(shift - 130.0);
        assert!(!r.over && r.alert);
    }

    #[test]
    fn rl17_no_shift_cue_shows_no_warning_no_shift_and_no_tile_but_the_limiter() {
        let pal = palette();
        let shift = effective_shift_rpm(LIMITER_RPM, 0.97);
        let sig = |rpm: f32, on_limiter: bool| Signals {
            rpm,
            max_rpm: LIMITER_RPM,
            limiter_rpm: LIMITER_RPM,
            on_limiter,
            shift_rpm: shift,
            shift_fraction: rpm / shift,
            gear: Gear::Forward(6),
            top_gear: true,
            no_shift_cue: true,
            ..Signals::default()
        };
        let mut a = RevArch::default();
        for rpm in [0.95 * shift, shift + 0.5, LIMITER_IN_PCT * LIMITER_RPM - 1.0] {
            a.update(&sig(rpm, false), &pal, HYST, 95, DT, false);
            assert!(!a.alert && !a.over && !a.lamps.held(), "{rpm}");
        }
        a.update(&sig(8680.0, true), &pal, HYST, 95, DT, false);
        assert!(a.lamps.held() && a.lamps.light() == 1.0, "the limiter still shows");
        // The engine bounces 5% off it: the run holds, although the revs are under the stage.
        let bounce = Signals {
            limiter_held: true,
            ..sig(0.93 * LIMITER_RPM, false)
        };
        a.update(&bounce, &pal, HYST, 95, DT, false);
        assert!(a.lamps.held() && a.count(95) == 93, "the run lets go in a bounce");
    }

    #[test]
    fn the_limiter_always_implies_the_shift_at_any_osd_point() {
        // RL6 at OSD shift points 0.80, 0.97 and 1.00: sweep the rpm up and down.
        for pct in [0.80, 0.97, 1.00] {
            let mut g = Rig::new();
            for i in (0..=2000).chain((0..=2000).rev()) {
                let rpm = LIMITER_RPM * i as f32 / 2000.0;
                let r = g.feed(rpm, LIMITER_RPM, pct);
                assert!(!r.lamps.held() || r.over, "pct {pct} rpm {rpm}");
                assert!(!r.over || r.alert, "pct {pct} rpm {rpm}");
            }
        }
    }

    #[test]
    fn the_marker_sits_at_the_live_shift_point_on_any_limiter() {
        // RL15: the shift point is placed from the car's numbers, never a fixed numeral.
        for max in [4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 18_000.0, 21_000.0] {
            let mut g = Rig::new();
            assert!(
                (g.feed(0.5 * max, max, 0.97).mark.unwrap_or(-1.0) - 0.97).abs() < 1e-4,
                "{max}"
            );
            // A shift point above the latch is clamped under it.
            let mut g = Rig::new();
            let m = g.feed(0.5 * max, max, 1.0).mark.unwrap_or(-1.0);
            assert!((m - LIMITER_IN_PCT).abs() < 1e-4, "{max}");
        }
        let m = marker_points(0.97);
        assert!(((m[0] - b(ARCH.c)).length() - geom::MARKER_R[0]).abs() < 0.5);
        // No limiter: no marker, a dark arch.
        let mut g = Rig::new();
        let r = g.feed(3000.0, 0.0, 0.97);
        assert!(r.mark.is_none() && r.count(95) == 0 && !r.over);
    }

    #[test]
    fn on_the_limiter_the_run_is_pale_and_still_and_only_the_white_lenses_flash() {
        let mut g = Rig::new();
        let shift = effective_shift_rpm(LIMITER_RPM, 0.97);
        g.at(shift + 0.5);
        let red = g.arch.colors(&g.pal).0;
        assert!(g.arch.core(&g.pal).is_some());
        let mut on = 0;
        for i in 0..60 {
            g.at(LIMITER_RPM);
            let (body, head) = g.arch.colors(&g.pal);
            // One pink, darker than the lens at the shift point (RL11), and no white in it.
            assert_eq!(body, head);
            assert!((body.luminance() - PALE_LIGHT).abs() < 1e-3 && body != red);
            assert!(g.arch.core(&g.pal).is_none() && g.arch.count(95) == 93, "frame {i}");
            on += u32::from(g.arch.lamps.light() == 1.0);
        }
        assert_eq!(on, 30, "50% duty at 60 Hz");
    }

    #[test]
    fn the_tile_names_the_next_gear_and_hands_over_within_six_frames() {
        let tokens = Tokens::default();
        let mut t = Tile::new(&tokens);
        let dt = 1.0 / 60.0;
        t.update(Gear::Forward(4), false, true, dt);
        assert_eq!(t.digit, Some(5));
        t.update(Gear::Forward(5), true, true, dt);
        assert!(t.flash && t.fold == Some(0.0));
        let mut frames = 0;
        while t.shown() {
            t.update(Gear::Forward(5), false, true, dt);
            frames += 1;
            assert!(frames < 10);
        }
        assert!(frames <= 7, "{frames}");
        // Gear 10 is the top: no tile; neutral and reverse never get one.
        for g in [Gear::Forward(10), Gear::Neutral, Gear::Reverse] {
            let mut t = Tile::new(&tokens);
            t.update(g, false, true, dt);
            assert!(!t.shown());
        }
    }

    #[test]
    fn the_timer_keeps_the_last_finished_run() {
        let mut t = RunTimer::default();
        let dt = 0.01;
        t.update(0.0, &RUNS_MPH, max_rise(SpeedUnit::Mph), dt);
        // 10 mph a second: 60 at 6 s, 100 at 10 s.
        let mut v = 0.0;
        for _ in 0..1010 {
            v += 0.1;
            t.update(v, &RUNS_MPH, max_rise(SpeedUnit::Mph), dt);
        }
        assert_eq!(t.last.map(|l| l.0), Some(1));
        let centi = t.last.map_or(0, |l| l.1);
        // The clock starts on the last frame under the 0.5 mph standstill window (0.4 mph,
        // 0.04 s into the ramp), so 100 mph reads 9.96 s, give or take the sum's rounding.
        assert!((centi - 996).abs() <= 2, "{centi}");
        // Lifting off drops the run in progress, but keeps the result.
        t.update(v - 10.0, &RUNS_MPH, max_rise(SpeedUnit::Mph), dt);
        assert!(t.t.is_none() && t.last.is_some());
        // A run that never left a standstill shows nothing.
        let mut fresh = RunTimer::default();
        fresh.update(50.0, &RUNS_MPH, max_rise(SpeedUnit::Mph), dt);
        assert!(fresh.last.is_none());
        // A jump from a standstill to 80 mph in one frame (a rewind or a reset) records nothing.
        let mut jump = RunTimer::default();
        jump.update(0.0, &RUNS_MPH, max_rise(SpeedUnit::Mph), 1.0 / 60.0);
        for _ in 0..20 {
            jump.update(80.0, &RUNS_MPH, max_rise(SpeedUnit::Mph), 1.0 / 60.0);
        }
        assert!(jump.last.is_none() && jump.t.is_none());
    }

    #[test]
    fn the_research_fallbacks_hold() {
        assert!((torque_nm(300_000.0, 7000.0) - 409.3).abs() < 0.1);
        assert!((body_slip_deg(3.0, 20.0) - 8.53).abs() < 0.01);
        assert_eq!(torque_nm(300_000.0, 0.0), 0.0);
    }

    #[test]
    fn static_print_stays_under_the_cap() {
        let pal = palette();
        for k in [RIM_LIGHT, MARKER_LIGHT, 1.0] {
            let c = static_ink(pal.roles.ink.intensity(k));
            assert!(c.luminance() <= STATIC_LUMA + 1e-3);
        }
        assert_eq!(cells(486), 3);
        assert_eq!(cells(1001), 4);
    }

    #[test]
    fn the_arch_holds_the_limiter_look_and_only_its_last_two_lenses_flash() {
        let theme = fh6_core::ClusterTheme::Gt7CockpitPro;
        crate::no_gpu::assert_strip_on_the_limiter(
            theme,
            Gt7CockpitPro::new,
            |dash| dash.rev.lamps,
            |dash, pal| Some(dash.rev.colors(pal).0),
        );
        crate::common::gt7::assert_the_run_rests_on_the_limiter(theme, Gt7CockpitPro::new, |dash, pal| {
            let rev = &dash.rev;
            RunState {
                over: rev.over,
                held: rev.lamps.held(),
                lit: rev.count(ARCH.ticks),
                colors: rev.colors(pal),
                core: rev.core(pal),
                tile: dash.tile.shown().then_some(dash.tile.digit).flatten(),
            }
        });
    }

    #[test]
    fn the_white_lenses_and_their_light_stay_inside_42_px() {
        // From the lenses' own corners: `Shape::bounds` takes a slanted line as a capsule.
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for i in ARCH.ticks - LIMITER_LENSES..ARCH.ticks {
            let Shape::Line { a, b, width_a, .. } = ARCH.lens(i, HOT_INSET) else {
                panic!("a lens is a line");
            };
            let side = (b - a).normalize_or_zero().perp() * (width_a * 0.5);
            for corner in [a - side, a + side, b - side, b + side] {
                (lo, hi) = (lo.min(corner), hi.max(corner));
            }
        }
        let pair = hi - lo + Vec2::splat(2.0 * crate::common::gt7::EDGE_REACH * HOT_EDGE.0);
        assert!(pair.x <= 42.0 && pair.y <= 42.0, "{pair:?}");
    }

    #[test]
    fn rl3_the_pale_lens_is_brightest_at_its_middle_and_has_the_mean_light_it_is_asked_for() {
        let pale = gt7::red_pink(PALE_LIGHT).intensity(1.0 / PALE_FALLOFF);
        let mut last = Vec2::ZERO;
        for i in [0, 47, 92] {
            let r = ARCH.lens_box(i, LIT_INSET);
            let Shape::Line { a, b, width_a, .. } = ARCH.lens(i, LIT_INSET) else {
                panic!("a lens is a line");
            };
            assert!(
                (r.center() - (a + b) * 0.5).length() < 0.01 && r.center() != last,
                "lens {i}"
            );
            assert!((r.width() - (b - a).length()).abs() < 0.01, "lens {i}");
            last = r.center();
            let lens = LimiterLamps::red_lens(pale, r);
            let (mut sum, n) = (0.0, 48);
            for k in 0..n * n {
                // The middle of cell k of a 48 by 48 grid over the lens.
                let at = |c: i32, side: f32| ((c as f32 + 0.5) / n as f32 - 0.5) * side;
                let at = vec2(at(k % n, width_a), at(k / n, r.height()));
                sum += lens.sample(at.length() / (0.5 * r.width())).luminance();
            }
            let mean = sum / (n * n) as f32;
            assert!((mean - PALE_LIGHT).abs() < 1e-3, "lens {i}: {mean}");
            let (middle, rim) = (lens.sample(0.0), lens.sample(1.0));
            assert!(
                middle.luminance() > 1.6 * rim.luminance() && middle.r <= 1.0,
                "lens {i}"
            );
        }
    }
}
