//! Drift Glass (`ClusterTheme::DriftGlass`), catalog row 5: Motorsport, Modern Digital 2027
//! family, cockpit. Board: Penpot page `07 · DriftGlass`, boards `… · v3` ("the judge's line",
//! `BOARD.md`).
//!
//! A drift scoring dash built the way real drift displays are built (`RESEARCH.md` §15, after
//! TJX turned the smoked-visor v2 down as "too ai"): a straight bar of 15 discrete shift LEDs in
//! their own housing, the gear as the one oversized figure, DriftBox's label-bar tiles for the
//! live angle and the speed, and as its signature the Formula Drift 2026 judging view, live:
//! the car seen from above on a dim tarmac plane, turned by its slip angle against the travel
//! direction (always up the window), with its own body drift line and wheelbase drift line
//! sweeping back behind it. An angle trace and a result card laid out like BMW's M Drift
//! Analyser (LAST and BEST: peak, time, length, score) report the slides.
//!
//! Zone table (local 4K px round the cockpit anchor (1920, 1835); the numbers are
//! [`geom::COCKPIT`]):
//!
//! | Zone | Element | Place | Rank |
//! |---|---|---|---|
//! | Z1 | 15 LEDs in a black-glass bar on a black-chrome plinth (Blender); LED 1 is the SPIN lamp, LED 15 the over-rotation lamp | 1000 × 48 at y −291, pitch 62 | 1 |
//! | Z2 | The gear, Saira Condensed 800 | size 300 centred on x 0, baseline −23 | 1 |
//! | Z3 | ANGLE (signed, the palette's primary while sliding) with PEAK or SPIN under it; SPEED with the unit as its label | x −670..−250 and 250..670, values size 160 on baseline −45 | 2 |
//! | Z4 | The judge's line: tarmac (ComfyUI), the car (Blender) turned by β, the body line's edges (primary), the wheelbase line (dashed), smoke in the band, the kerb hatch, the BEST run's ghost, the black-chrome rim and the cover glass (Blender) | 580 × 210 from (−290, 17), the car at (0, 83), 22 px per metre | 3 |
//! | Z5 | The angle trace: 6 s, ±90°, right-hand up, the run's peak marked | 340 × 170 from (−670, 37) | 4 |
//! | Z6 | The result card (LAST, BEST) and the driver's name over it | x 290..680, header 57, rows 123 and 183 | 4 |
//! | Z7 | The car's logo or brand name | right-aligned to x 670 on the bar's line | 5 |
//!
//! Signature moment, the judge's line: from the first degrees of slip the car turns against its
//! own travel and the two drift lines widen behind it as it is swept sideways, the band filling
//! with the rear tyres' smoke and hatched where a rear wheel rides a kerb. The trace marks the
//! run's peak; when the slide ends (under 4° for 300 ms, so a transition stays one run) its PEAK
//! stays 1.5 s under the angle and the card fills, the LAST row bright for 4 s. SPIN (over 100°,
//! or over 45° under 10 km/h) voids the run, lights LED 1 and takes the PEAK line.
//!
//! The LED bar behaves like a race dash's (RESEARCH §2.2, MoTeC SLM-C): seven rpm steps that
//! fill in pairs from LEDs 2 and 14 to the centre, green, amber, red; each step held until the
//! rpm falls below its own threshold less the tokens' hysteresis; the whole bar steady in the
//! palette's shift lamp from the shared shift rpm; on the shared limiter latch
//! (`Signals::on_limiter`) it flashes on its own clock (10 Hz, starting lit) with the outer
//! pair steady. The driver's limiter style can make the flash the 2 Hz breath, or hold it steady.
//!
//! Telemetry: velocity x/z (β, computed here from the raw packet and unwrapped across ±180°:
//! RESEARCH §6.1, E3), acceleration x/z (the path's curvature, the normal acceleration over the
//! speed; and lateral G for the light), speed, rpm with the limiter and the tokens' shift point,
//! gear, brake (the car's brake lights), the rear tyres' combined slip and slip ratio (smoke in
//! the band, §6.8), the rear rumble-strip flags (the kerb hatch) and the distance travelled (a
//! run's length). The path is integrated from acceleration, a verified field, rather than from
//! the yaw rate the research first named, whose sign is not verified (§6.2).
mod drift;
mod geom;
mod hardware;
// The v8 rebuild (`BOARD.md`): its logic lands before its drawing, so only the tests use it yet.
#[cfg(test)]
mod kerb;

use crate::common::hero_gear::HeroGear;
use crate::common::shift::{draw_pod, PodShape, PodStyle};
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use core::cell::Cell;
use core::fmt::Write as _;
use drift::{Drift, Inputs, PathPoint, PATH_POINTS, TRACE_POINTS};
use fh6_kit::cluster::Setup;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::{
    vec2, Align, Cluster, Color, FontId, FontRole, FrameInput, Gear, Hysteresis, Layout, LimiterStyle, Logo, LogoZone,
    Paint, Painter, Palette, Rect, Shape, Signals, SpeedUnit, StackStr, Strobe, StrobeClock, Stroke, TextStyle, Tokens,
    VAlign, Vec2, MIN_LIMITER_RPM,
};
use geom::{rect, Geom, COCKPIT};
use hardware::Sprites;

/// Shares of the ink's light, from the board's opacities over black (sRGB) taken to linear
/// light (o^2.2), so the render shows what the board shows.
const LABEL_LIGHT: f32 = 0.218; // 50 %
const RULE_LIGHT: f32 = 0.029; // 20 %
const SUB_LIGHT: f32 = 0.349; // 62 %
const SCALE_LIGHT: f32 = 0.133; // 40 %
const CAPTION_LIGHT: f32 = 0.173; // 45 %
const TRACE_LINE_LIGHT: f32 = 0.793; // 90 %
const TRACE_FRAME_LIGHT: f32 = 0.0094; // 12 %
const TRACE_ZERO_LIGHT: f32 = 0.043; // 24 %
const TRACE_45_LIGHT: f32 = 0.0063; // 10 %
const TRACE_SECOND_LIGHT: f32 = 0.0014; // 5 %
/// The BEST row (62 %); the LAST row fades from full to it over the card's 4 s.
const BEST_LIGHT: f32 = 0.349;
/// The angle readout while no slide shows: dim, and still 4.7:1 on black.
const ANGLE_IDLE_LIGHT: f32 = 0.2;
/// Luminance cap of the parts that never change (tokens `staticLumaMaxPct` 20).
const STATIC_LUMA: f32 = 0.19;
/// Letter spacing (em) of the board's type: labels +3 px at 26, the sub-line +2 at 30, the
/// header, the caption and the name +2 at 20 and 22, the logo +4 at 22.
const LABEL_TRACKING: f32 = 3.0 / 26.0;
const SUB_TRACKING: f32 = 2.0 / 30.0;
const SMALL_TRACKING: f32 = 2.0 / 20.0;
const ROW_TRACKING: f32 = 2.0 / 22.0;
const LOGO_TRACKING: f32 = 4.0 / 22.0;
/// The kit's tabular cell (em): the value face's tracking is its widest digit less this, so
/// the tabular figures keep the face's own spacing.
const TABULAR_CELL_EM: f32 = 0.6;
/// The bar's shift steps: pairs from LEDs 2 and 14 in to LED 8 (LEDs 1 and 15 are lamps).
const STEPS: usize = 7;
/// A lit LED's glow.
const LED_GLOW_SIGMA: f32 = 8.0;
const LED_GLOW: f32 = 0.5;
/// The body drift line's edges: width and coverage over the tarmac (board: primary 75 %).
const EDGE_W: f32 = 1.5;
const EDGE_ALPHA: f32 = 0.6;
/// The band's tint with no smoke and with full smoke (board: primary 7 %).
const BAND_ALPHA: [f32; 2] = [0.008, 0.03];
/// The wheelbase drift line: width, coverage (board: ink 45 %) and dash (on, off).
const WB_W: f32 = 1.0;
const WB_ALPHA: f32 = 0.2;
const WB_DASH: [f32; 2] = [6.0, 4.0];
/// The BEST run's ghost line (board: ink 32 %).
const GHOST_W: f32 = 1.0;
const GHOST_ALPHA: f32 = 0.085;
/// The kerb hatch: a box reaching in from the band's edge (across, along) and its bars.
const KERB_BOX: [f32; 2] = [30.0, 10.0];
const KERB_BARS: usize = 5;
/// The travel arrow over the tarmac (board: ink 55 %, held to the static cap).
const ARROW_ALPHA: f32 = 0.19;
const ARROW_W: f32 = 1.5;
/// The brake lights: their light at full brake, and the brake below which they are off.
const BRAKE_LIGHT: f32 = 0.9;
const BRAKE_ON: f32 = 0.05;
/// The brake lights' size (across, along) and inset from the tail (local px).
const BRAKE_LAMP: [f32; 3] = [9.0, 2.5, 2.0];
/// Past the window by this much a path point is no longer drawn.
const PATH_MARGIN: f32 = 24.0;
/// The trace shows its full light only when a sample in it is past this angle (degrees);
/// a flat trace at rest is held to the static cap.
const TRACE_ACTIVE_DEG: f32 = 4.0;

/// The faces.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    /// The gear (Saira Condensed 800).
    gear: FontId,
    /// The values (Saira Condensed 600).
    value: FontId,
    /// Labels, the sub-line, the card's labels, the logo (Titillium Web 600).
    label: FontId,
}

/// The rev light's state: lit steps, the steady shift point and the limiter flash. Every
/// threshold is a shared Signals value (rev-limiter spec RL8): the steps and the shift point
/// read `shift_rpm`, the limiter reads `on_limiter`, and the release hysteresis is the tokens'
/// `revStages.hysteresisRpm`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Bar {
    /// The release hysteresis of every step and of the shift point (rpm, from the tokens).
    hysteresis_rpm: f32,
    steps: usize,
    shift: bool,
    limiter: bool,
    clock: StrobeClock,
    strobe_on: bool,
    breath: f32,
    /// The gear last seen, and whether the bar is held dark after an upshift until the revs
    /// fall below the shift point (no stale strobe over the new gear, DGM14).
    gear: Gear,
    held: bool,
}

/// The threshold (share of the shift rpm) of step `s` (0 = the outer pair): the steps share the
/// range from the first rev stage to the shift point.
fn step_threshold(s: usize, start: f32) -> f32 {
    start + s as f32 / STEPS as f32 * (1.0 - start)
}

impl Bar {
    fn new(tokens: &Tokens) -> Self {
        Self {
            hysteresis_rpm: finite(tokens.rev_stages.hysteresis_rpm).max(0.0),
            steps: 0,
            shift: false,
            limiter: false,
            clock: StrobeClock::default(),
            strobe_on: false,
            breath: 1.0,
            gear: Gear::default(),
            held: false,
        }
    }

    /// `style` is the driver's limiter style (`FrameInput::limiter_style`).
    fn update(&mut self, sig: &Signals, pal: &Palette, t: f32, dt: f32, style: impl Into<LimiterStyle>) {
        // Without a usable limiter the telemetry has not named the car: the light stays dark.
        let shift_rpm = finite(sig.shift_rpm);
        let named = finite(sig.limiter_rpm) >= MIN_LIMITER_RPM && shift_rpm >= 1.0;
        let f = if named {
            (finite(sig.rpm) / shift_rpm).max(0.0)
        } else {
            0.0
        };
        let start = finite(pal.stages[0]).clamp(0.0, 0.99);
        let hyst = if named { self.hysteresis_rpm / shift_rpm } else { 0.0 };
        // An upshift takes the shift: the bar goes dark over the new gear until the revs have
        // fallen below the shift point, then follows them again.
        if let (Gear::Forward(was), Gear::Forward(now)) = (self.gear, sig.gear) {
            if now > was {
                self.held = true;
            }
        }
        self.gear = sig.gear;
        if self.held && f < 1.0 - hyst {
            self.held = false;
        }
        if self.held {
            self.steps = 0;
            self.shift = false;
            self.limiter = false;
            self.clock.update(false, dt);
            self.strobe_on = false;
            self.breath = 1.0;
            return;
        }
        let target = (0..STEPS).filter(|&s| f >= step_threshold(s, start)).count();
        if target >= self.steps {
            self.steps = target;
        } else {
            while self.steps > target && f < step_threshold(self.steps - 1, start) - hyst {
                self.steps -= 1;
            }
        }
        // The limiter is the shared latch, and it implies the shift (RL6). The shift is a steady
        // state: nothing here counts time past the shift point (RL7).
        self.limiter = named && sig.on_limiter;
        self.shift = self.limiter || if self.shift { f >= 1.0 - hyst } else { f >= 1.0 };
        if self.shift {
            self.steps = STEPS;
        }
        self.clock.update(self.limiter, dt);
        self.strobe_on = Strobe::LIMITER.lit(&self.clock);
        // The strobe reads `strobe_on`; the breath and the steady lamp read this level.
        self.breath = match style.into() {
            LimiterStyle::Breath => Strobe::breath(t),
            LimiterStyle::Strobe | LimiterStyle::Steady => 1.0,
        };
    }
}

/// The Drift Glass cluster.
#[derive(Debug, Clone)]
pub struct DriftGlass {
    faces: Faces,
    /// The faces resolved in `new()`, brought back when the user clears their display font.
    own: Faces,
    /// The display role at creation, and the display font last seen, to notice a user font.
    role_display: FontId,
    seen_display: FontId,
    sprites: Sprites,
    sig: Signals,
    calm: bool,
    /// True until the first frame: a cluster built mid-race shows what it finds.
    fresh: bool,
    logo: Logo,
    /// The same logo held to [`LogoZone::Brand`]: with [`LogoZone::Both`] the zone beside the bar
    /// keeps the brand and the custom name gets its own line over the card (the zone is too
    /// low for two lines), as Bosch DDU prints it on its chin.
    brand_logo: Logo,
    light: VirtualLight,
    gear: HeroGear,
    speed: TabularSpeed,
    /// The angle readout: whole degrees with a 1° hysteresis (the real meter's accuracy).
    angle: Hysteresis,
    angle_shown: i64,
    bar: Bar,
    drift: Drift,
    brake: f32,
    /// Metres of tarmac scrolled under the car, wrapped at the texture's span.
    scroll_m: f32,
    /// The value face's digit tracking (em), measured on the first draw with that face.
    tracking: Cell<Option<(FontId, f32)>>,
}

impl DriftGlass {
    /// Builds the cluster: faces, springs, the drift model's fixed buffers and the rendered
    /// hardware (procedural without it).
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let sprites = Sprites::load(setup);
        let t = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 800, false).unwrap_or(display),
            value: setup.fonts.find("Saira Condensed", 600, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
        };
        Self {
            faces,
            own: faces,
            role_display: display,
            seen_display: display,
            sprites,
            sig: Signals::default(),
            calm: false,
            fresh: true,
            logo: Logo::default(),
            brand_logo: Logo::default(),
            light: VirtualLight::new(t),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            angle: Hysteresis::new(0.0, 1.0),
            angle_shown: 0,
            bar: Bar::new(t),
            drift: Drift::new(),
            brake: 0.0,
            scroll_m: 0.0,
            tracking: Cell::new(None),
        }
    }
}

impl Cluster for DriftGlass {
    fn update(&mut self, input: &FrameInput<'_>) {
        // The drift model sees the whole gap (a pause over 0.5 s starts it again, E12); the
        // springs and clocks never see more than a quarter second.
        let raw_dt = finite(input.dt).max(0.0);
        let dt = raw_dt.min(0.25);
        let sig = *input.signals;
        self.sig = sig;
        self.calm = input.reduced_flash;
        // A user display font replaces the gear and the values; back on the role, the dash's
        // own faces return.
        let display = input.fonts.display;
        if display != self.seen_display {
            self.seen_display = display;
            self.faces = if display == self.role_display {
                self.own
            } else {
                Faces {
                    gear: display,
                    value: display,
                    ..self.own
                }
            };
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
            self.brand_logo.clone_from(input.logo);
            self.brand_logo.zone = LogoZone::Brand;
        }

        self.bar.update(&sig, input.palette, input.t, dt, input.limiter_style);
        if self.fresh {
            self.gear.snap(sig.gear);
        }
        self.gear.update(sig.gear, 0.0, dt);
        self.speed.update(sig.speed);

        let t = input.telemetry;
        let rear_slip = [
            t.tire_combined_slip_rl,
            t.tire_combined_slip_rr,
            t.tire_slip_ratio_rl.abs(),
            t.tire_slip_ratio_rr.abs(),
        ]
        .into_iter()
        .map(finite)
        .fold(0.0, f32::max);
        let inputs = Inputs {
            vx: t.velocity_x,
            vz: t.velocity_z,
            ax: t.acceleration_x,
            az: t.acceleration_z,
            speed: sig.speed_ms,
            reverse: sig.gear == Gear::Reverse,
            rear_slip,
            kerb: [t.wheel_on_rumble_strip_rl != 0, t.wheel_on_rumble_strip_rr != 0],
            distance: t.distance_traveled,
        };
        self.drift.update(&inputs, raw_dt);
        self.angle_shown = self.angle.update(self.drift.side());

        let span = hardware::TARMAC_SPAN_PX / COCKPIT.px_per_m;
        self.scroll_m = (self.scroll_m + finite(sig.speed_ms).max(0.0) * dt).rem_euclid(span);
        self.brake = finite(sig.brake).clamp(0.0, 1.0);
        self.light.update(sig.g_lat, dt);
        self.fresh = false;
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        let g = &COCKPIT;
        let pal = *p.palette();
        let (k, off) = geom::fit(g, layout.envelope);
        p.scoped(|p| {
            p.translate(off);
            p.scale(k);
            let w = hardware::light_weights(self.light.angle());
            self.sprites.draw_bar(p, g, &pal, w);
            self.draw_leds(p, g, &pal);
            self.draw_logo(p, g, &pal);
            self.draw_gear(p, g, &pal);
            self.draw_tiles(p, g, &pal);
            self.draw_window(p, g, &pal, w);
            self.draw_trace(p, g, &pal);
            self.draw_card(p, g, &pal);
        });
    }

    fn animating(&self) -> bool {
        self.bar.limiter || self.gear.animating() || self.drift.animating()
    }
}

impl DriftGlass {
    /// The value face's tracking (em): its widest digit's advance less the kit's tabular cell.
    fn digit_tracking(&self, p: &Painter<'_>) -> f32 {
        let font = self.faces.value;
        if let Some((f, t)) = self.tracking.get() {
            if f == font {
                return t;
            }
        }
        let cap = 100.0;
        let style = TextStyle::new(font, cap);
        let em = cap / p.fonts().cap_ratio(font).max(0.1);
        let widest = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]
            .iter()
            .map(|d| p.measure(d, &style).width)
            .filter(|w| w.is_finite())
            .fold(0.0, f32::max);
        let t = if widest > 0.0 {
            (widest / em - TABULAR_CELL_EM).clamp(-0.3, 0.5)
        } else {
            0.0
        };
        self.tracking.set(Some((font, t)));
        t
    }

    /// The colour of LED `i` this frame, or `None` when it is dark (the plate's lens shows).
    fn led_color(&self, i: usize, n: usize, pal: &Palette) -> Option<Color> {
        let last = n.saturating_sub(1);
        let outer = i == 0 || i == last;
        let lamp = if i == 0 {
            self.drift.spin()
        } else if i == last {
            self.drift.over_rotation()
        } else {
            false
        };
        if lamp {
            return Some(pal.roles.caution);
        }
        let bar = &self.bar;
        // The shift colour as a lit lamp: never darker than the build-up before it (RL11).
        let shift_lamp = pal.shift_lamp();
        if bar.limiter {
            if outer {
                return Some(shift_lamp);
            }
            return if self.calm {
                Some(shift_lamp.fade(bar.breath))
            } else {
                bar.strobe_on.then_some(shift_lamp)
            };
        }
        if bar.shift {
            return Some(shift_lamp);
        }
        if outer {
            return None;
        }
        let s = (i - 1).min(last - 1 - i);
        let start = finite(pal.stages[0]).clamp(0.0, 0.99);
        (s < bar.steps).then(|| pal.rev_stage(step_threshold(s, start)))
    }

    /// Z1: the lit LEDs inside the plate's lenses.
    fn draw_leds(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let style = PodStyle {
            glow_sigma: LED_GLOW_SIGMA,
            glow: LED_GLOW,
            ..PodStyle::default().with_shape(PodShape::Jewel)
        };
        for i in 0..g.leds {
            if let Some(color) = self.led_color(i, g.leds, pal) {
                let lens = Rect::from_center_size(g.led_c(i), Vec2::splat(2.0 * g.lens_r));
                draw_pod(p, lens, Some(color), &style, pal);
            }
        }
    }

    /// Z7: the logo zone as the OSD's "Logo shows" sets it (the brand, or the custom name; the
    /// brand for Both, whose name line is over the card), right-aligned to the speed tile's edge.
    fn draw_logo(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let zone = rect(g.logo);
        let shown = if self.logo.zone == LogoZone::Both {
            &self.brand_logo
        } else {
            &self.logo
        };
        let name_mode = shown.zone == LogoZone::Name && !shown.custom_name.trim().is_empty();
        let color = static_ink(pal.roles.ink.intensity(SCALE_LIGHT));
        let style = LogoStyle {
            tint: color,
            text: Paint::Solid(color),
            cap: cap_of(p, self.faces.label, g.logo_size),
            tracking: LOGO_TRACKING,
            ..LogoStyle::new(self.faces.label)
        };
        // The width logo::draw will use, so the mark ends on the zone's right edge.
        let image = if name_mode { None } else { shown.image };
        let used = match image.and_then(|i| p.images().source_size(i)) {
            Some(size) => logo::fit(zone, size).width(),
            None => {
                let mut buf = [0u8; 64];
                let text = logo::wordmark(shown, &mut buf);
                let ts = TextStyle::new(style.font, style.cap).tracking(style.tracking);
                let inner = zone.width() - 2.0 * zone.width().min(zone.height()) * logo::SAFE_PADDING;
                p.measure(text, &ts).width.min(inner)
            }
        };
        let dx = if used.is_finite() {
            zone.max.x - (zone.center().x + used * 0.5)
        } else {
            0.0
        };
        logo::draw(p, zone.translate(vec2(dx, 0.0)), shown, &style);
    }

    /// Z2: the gear, with the tokens' gear motion; a two-digit gear is set smaller to fit.
    fn draw_gear(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let gear = self.gear.gear();
        let label = gear.label();
        // Neutral is the full ink like a forward gear (rank 1 in every state); reverse keeps its
        // warning colour.
        let color = match gear {
            Gear::Neutral => pal.roles.ink,
            _ => self.gear.color(pal),
        };
        let cap = cap_of(p, self.faces.gear, g.gear_size);
        let mut style = TextStyle::new(self.faces.gear, cap)
            .paint(color)
            .align(Align::Center, VAlign::Baseline);
        let width = p.measure(label, &style).width;
        if width > g.gear_max_w && width.is_finite() {
            style.cap = cap * g.gear_max_w / width;
        }
        let (dy, scale) = self.gear.entry();
        let pivot = vec2(g.gear_x, g.gear_base - style.cap * 0.5);
        p.scoped(|p| {
            p.translate(pivot + vec2(0.0, dy));
            p.scale(scale);
            p.text(vec2(0.0, style.cap * 0.5), label, &style);
        });
    }

    /// Z3: the ANGLE and SPEED tiles: label bar, rule, value; PEAK or SPIN under the angle.
    fn draw_tiles(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let ink = pal.roles.ink;
        let label_cap = cap_of(p, self.faces.label, g.label_size);
        let label = TextStyle::new(self.faces.label, label_cap)
            .paint(static_ink(ink.intensity(LABEL_LIGHT)))
            .tracking(LABEL_TRACKING)
            .align(Align::Left, VAlign::Baseline);
        let rule = static_ink(ink.intensity(RULE_LIGHT));
        let unit = match self.sig.unit {
            SpeedUnit::Mph => "MPH",
            SpeedUnit::Kmh => "KM/H",
        };
        for (x, text) in [(g.angle_x, "ANGLE"), (g.speed_x, unit)] {
            p.text(vec2(x[0], g.label_base), text, &label);
            p.fill(&Shape::rect(Rect::from_xywh(x[0], g.rule_y, x[1] - x[0], 1.0)), rule);
        }

        let cap = cap_of(p, self.faces.value, g.value_size);
        let tracking = self.digit_tracking(p);
        let value = TextStyle::new(self.faces.value, cap)
            .tabular()
            .tracking(tracking)
            .align(Align::Right, VAlign::Baseline);
        let em = cap / p.fonts().cap_ratio(self.faces.value).max(0.1);
        // The kit centres each digit in its cell: this moves the run so the widest digit's
        // advance ends on the edge.
        let bias = 0.5 * tracking * em;

        let speed = self.speed.value().clamp(0, 999);
        p.number(
            vec2(g.speed_x[1] + bias, g.value_base),
            speed,
            digits(speed),
            &value.paint(ink),
            None,
        );

        // The angle: signed whole degrees, the degree sign on the tile's edge.
        let color = if self.drift.shown() {
            pal.primary
        } else {
            ink.intensity(ANGLE_IDLE_LIGHT)
        };
        let deg = TextStyle::new(self.faces.value, cap)
            .paint(color)
            .align(Align::Right, VAlign::Baseline);
        let deg_w = p.measure("°", &deg).width;
        let deg_w = if deg_w.is_finite() { deg_w } else { 0.0 };
        p.text(vec2(g.angle_x[1], g.value_base), "°", &deg);
        let magnitude = self.angle_shown.unsigned_abs().min(999) as i64;
        let field = p.number(
            vec2(g.angle_x[1] - deg_w + bias, g.value_base),
            magnitude,
            digits(magnitude),
            &value.paint(color),
            None,
        );
        if self.angle_shown < 0 {
            // The minus ends where the first digit's advance begins.
            p.text(vec2(field.min.x - bias, g.value_base), "\u{2212}", &deg);
        }

        let sub_cap = cap_of(p, self.faces.label, g.sub_size);
        let sub = TextStyle::new(self.faces.label, sub_cap)
            .tracking(SUB_TRACKING)
            .align(Align::Right, VAlign::Baseline);
        let at = vec2(g.angle_x[1], g.sub_base);
        if self.drift.spin() {
            p.text(at, "SPIN", &sub.paint(pal.roles.caution));
        } else if let Some(peak) = self.drift.peak() {
            let mut s = StackStr::<16>::new();
            let _ = write!(s, "PEAK {}°", whole(peak));
            p.text(at, s.as_str(), &sub.paint(ink.intensity(SUB_LIGHT)));
        }
    }

    /// Z4: the judge's line, inside the window, then the window's rim and cover glass.
    fn draw_window(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, w: [f32; 3]) {
        let win = rect(g.win);
        let ppm = g.px_per_m;
        let mut pts = [PathPoint::default(); PATH_POINTS];
        let n = self.drift.path_rel(&mut pts);
        // The path on screen, cut where it leaves the window, and its right-hand normals.
        let mut centre = [Vec2::ZERO; PATH_POINTS];
        let reach = win.expand(PATH_MARGIN);
        let mut m: usize = 0;
        for (dst, q) in centre.iter_mut().zip(&pts[..n]) {
            *dst = g.car_c + vec2(q.x, q.y) * ppm;
            m += 1;
            if !reach.contains(*dst) {
                break;
            }
        }
        let mut normal = [Vec2::ZERO; PATH_POINTS];
        for k in 0..m {
            let ahead = centre[k.saturating_sub(1)];
            let behind = centre[(k + 1).min(m.saturating_sub(1))];
            let t = (ahead - behind).normalize_or_zero();
            // A path that has not moved yet points up the window.
            let t = if t == Vec2::ZERO { vec2(0.0, -1.0) } else { t };
            normal[k] = t.perp();
        }
        let length: f32 = centre[..m].windows(2).map(|s| (s[1] - s[0]).length()).sum();
        let side = self.drift.side();
        // The tail swings out to the right in a left-hand slide (β negative), and to the left
        // in a right-hand one.
        let tail = if side > 0.0 { -1.0 } else { 1.0 };

        p.scoped(|p| {
            p.clip(win, g.win_r);
            self.sprites.draw_tarmac(p, g, pal, self.scroll_m);
            if length > 1.0 {
                let mut left = [Vec2::ZERO; PATH_POINTS];
                let mut right = [Vec2::ZERO; PATH_POINTS];
                for k in 0..m {
                    let h = pts[k].half_body * ppm;
                    left[k] = centre[k] - normal[k] * h;
                    right[k] = centre[k] + normal[k] * h;
                }
                // The band, each step tinted by its smoke.
                for k in 0..m.saturating_sub(1) {
                    let smoke = 0.5 * (pts[k].smoke + pts[k + 1].smoke);
                    let a = BAND_ALPHA[0] + (BAND_ALPHA[1] - BAND_ALPHA[0]) * smoke.clamp(0.0, 1.0);
                    let quad = [left[k], left[k + 1], right[k + 1], right[k]];
                    p.fill(&Shape::Polygon { points: &quad }, pal.primary.with_alpha(a));
                }
                // The wheelbase line, dashed.
                let wb = pal.roles.ink.with_alpha(WB_ALPHA);
                for sign in [-1.0, 1.0] {
                    let mut line = [Vec2::ZERO; PATH_POINTS];
                    for k in 0..m {
                        line[k] = centre[k] + normal[k] * (sign * pts[k].half_wb * ppm);
                    }
                    dashed(p, &line[..m], WB_W, wb, WB_DASH);
                }
                // The BEST run's ghost, on the tail's side.
                let mut ghost = [Vec2::ZERO; PATH_POINTS];
                let mut gn = 0;
                for k in 0..m {
                    let Some(h) = self.drift.ghost(k) else { break };
                    ghost[k] = centre[k] + normal[k] * (tail * h * ppm);
                    gn += 1;
                }
                if gn >= 2 {
                    p.fill(
                        &Shape::Polyline {
                            points: &ghost[..gn],
                            width: GHOST_W,
                            closed: false,
                        },
                        pal.roles.ink.with_alpha(GHOST_ALPHA),
                    );
                }
                // The body line's edges.
                let edge = pal.primary.with_alpha(EDGE_ALPHA);
                for e in [&left, &right] {
                    p.fill(
                        &Shape::Polyline {
                            points: &e[..m],
                            width: EDGE_W,
                            closed: false,
                        },
                        edge,
                    );
                }
                // The kerb hatch: every other kerb sample, reaching in from the band's edge.
                for k in (0..m).step_by(2) {
                    for (wheel, sign) in [(0, -1.0), (1, 1.0)] {
                        if pts[k].kerb[wheel] {
                            let at = if sign < 0.0 { left[k] } else { right[k] };
                            kerb_hatch(p, at, normal[k] * -sign, pal.roles.caution);
                        }
                    }
                }
            }
            // The travel arrow, then the car turned by its slip angle with its brake lights.
            let [ax, top, bottom, half] = g.arrow;
            let arrow = pal.roles.ink.with_alpha(ARROW_ALPHA);
            p.fill(&Shape::line(vec2(ax, top + 1.0), vec2(ax, bottom), ARROW_W), arrow);
            let head = [vec2(ax - half, top + half), vec2(ax, top), vec2(ax + half, top + half)];
            p.fill(
                &Shape::Polyline {
                    points: &head,
                    width: ARROW_W,
                    closed: false,
                },
                arrow,
            );
            p.scoped(|p| {
                p.rotate_about(side.to_radians(), g.car_c);
                self.sprites.draw_car(p, g, pal, g.car_c, w);
                if self.brake > BRAKE_ON {
                    let light = pal.roles.warning.intensity(BRAKE_LIGHT * self.brake);
                    let [across, along, inset] = BRAKE_LAMP;
                    let tail_y = g.car_c.y + drift::CAR_L_M * ppm * 0.5 - inset - along;
                    let half_w = drift::CAR_W_M * ppm * 0.5;
                    for sx in [-1.0, 1.0] {
                        let x = g.car_c.x + sx * (half_w - across * 0.5 - 3.0);
                        let lamp = Rect::from_center_size(vec2(x, tail_y + along * 0.5), vec2(across, along));
                        p.fill(&Shape::round_rect(lamp, along * 0.5), light);
                    }
                }
            });
        });
        self.sprites.draw_frame(p, g, pal, w);
    }

    /// Z5: the angle trace over the last 6 s, right-hand up, the run's peak ticked.
    fn draw_trace(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let r = rect(g.trace);
        let ink = pal.roles.ink;
        let mid = r.center().y;
        let k = r.height() * 0.5 / 90.0;
        p.stroke(
            &Shape::rect(r),
            static_ink(ink.intensity(TRACE_FRAME_LIGHT)),
            Stroke::inner(1.0),
        );
        let hline = |y: f32| Shape::rect(Rect::from_xywh(r.min.x, y - 0.5, r.width(), 1.0));
        p.fill(&hline(mid), static_ink(ink.intensity(TRACE_ZERO_LIGHT)));
        for d in [-45.0, 45.0] {
            p.fill(&hline(mid - d * k), static_ink(ink.intensity(TRACE_45_LIGHT)));
        }
        for s in 1..6 {
            let x = r.min.x + r.width() * s as f32 / 6.0;
            p.fill(
                &Shape::rect(Rect::from_xywh(x - 0.5, r.min.y, 1.0, r.height())),
                static_ink(ink.intensity(TRACE_SECOND_LIGHT)),
            );
        }

        let mut v = [0.0; TRACE_POINTS];
        let peak = self.drift.trace(&mut v);
        let active = v.iter().any(|a| a.abs() > TRACE_ACTIVE_DEG);
        let mut pts = [Vec2::ZERO; TRACE_POINTS];
        for (i, (dst, a)) in pts.iter_mut().zip(v).enumerate() {
            let x = r.min.x + r.width() * i as f32 / (TRACE_POINTS - 1) as f32;
            *dst = vec2(x, mid - a.clamp(-90.0, 90.0) * k);
        }
        let (line, dot) = if active {
            (ink.intensity(TRACE_LINE_LIGHT), ink)
        } else {
            (static_ink(ink.intensity(TRACE_LINE_LIGHT)), static_ink(ink))
        };
        p.fill(
            &Shape::Polyline {
                points: &pts,
                width: 1.6,
                closed: false,
            },
            line,
        );
        p.fill(&Shape::circle(pts[TRACE_POINTS - 1], 3.5), dot);
        if let Some(i) = peak {
            let c = pts[i.min(TRACE_POINTS - 1)];
            p.fill(&Shape::line(c - vec2(0.0, 9.0), c + vec2(0.0, 9.0), 2.0), ink);
        }

        let scale_cap = cap_of(p, self.faces.label, g.scale_size);
        let scale = TextStyle::new(self.faces.label, scale_cap)
            .paint(static_ink(ink.intensity(SCALE_LIGHT)))
            .align(Align::Right, VAlign::Baseline);
        for (text, base) in ["R 90", "0", "L 90"].into_iter().zip(g.scale_base) {
            p.text(vec2(g.scale_right, base), text, &scale);
        }
        let caption_cap = cap_of(p, self.faces.label, g.caption_size);
        let caption = TextStyle::new(self.faces.label, caption_cap)
            .paint(static_ink(ink.intensity(CAPTION_LIGHT)))
            .tracking(SMALL_TRACKING)
            .align(Align::Left, VAlign::Baseline);
        p.text(vec2(r.min.x, g.caption_base), "ANGLE \u{b7} 6 s", &caption);
    }

    /// Z6: the driver's name, and after the first scored run the LAST and BEST rows.
    fn draw_card(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let ink = pal.roles.ink;
        let label_ink = static_ink(ink.intensity(LABEL_LIGHT));
        let row_cap = cap_of(p, self.faces.label, g.card_label_size);
        let row_label = TextStyle::new(self.faces.label, row_cap)
            .paint(label_ink)
            .tracking(ROW_TRACKING)
            .align(Align::Left, VAlign::Baseline);
        // The custom name for "Logo shows: Both", when there is a brand to keep beside the bar
        // (otherwise the zone shows the name itself).
        let shows_brand = self.logo.image.is_some() || !self.logo.brand_name.trim().is_empty();
        if self.logo.zone == LogoZone::Both && shows_brand {
            let mut buf = [0u8; 64];
            let name = upper_name(&self.logo.custom_name, &mut buf);
            if !name.is_empty() {
                let mut style = row_label;
                let room = g.card_cols[3] - g.card_x;
                let w = p.measure(name, &style).width;
                if w > room && w.is_finite() {
                    style.cap *= room / w;
                }
                p.text(vec2(g.card_x, g.name_base), name, &style);
            }
        }

        let Some(last) = self.drift.last() else {
            return;
        };
        let best = self.drift.best().unwrap_or(last);
        let head_cap = cap_of(p, self.faces.label, g.card_head_size);
        let head = TextStyle::new(self.faces.label, head_cap)
            .paint(static_ink(ink.intensity(CAPTION_LIGHT)))
            .tracking(SMALL_TRACKING)
            .align(Align::Right, VAlign::Baseline);
        for (text, x) in ["PEAK", "TIME", "LEN", "SCORE"].into_iter().zip(g.card_cols) {
            p.text(vec2(x, g.card_head_base), text, &head);
        }
        p.fill(
            &Shape::rect(Rect::from_xywh(g.card_x, g.card_rule_y, g.card_cols[3] - g.card_x, 1.0)),
            static_ink(ink.intensity(RULE_LIGHT)),
        );
        let value_cap = cap_of(p, self.faces.value, g.card_size);
        let fresh = self.drift.card_fresh();
        let rows = [
            ("LAST", last, BEST_LIGHT + (1.0 - BEST_LIGHT) * fresh, g.card_rows[0]),
            ("BEST", best, BEST_LIGHT, g.card_rows[1]),
        ];
        for (text, run, light, base) in rows {
            p.text(vec2(g.card_x, base), text, &row_label);
            let style = TextStyle::new(self.faces.value, value_cap)
                .paint(ink.intensity(light))
                .align(Align::Right, VAlign::Baseline);
            let mut s = StackStr::<16>::new();
            let _ = write!(s, "{}°", whole(run.peak_deg));
            p.text(vec2(g.card_cols[0], base), s.as_str(), &style);
            s.clear();
            let _ = write!(s, "{:.1} s", finite(run.time_s).clamp(0.0, 999.9));
            p.text(vec2(g.card_cols[1], base), s.as_str(), &style);
            s.clear();
            let _ = write!(s, "{} m", whole(run.len_m));
            p.text(vec2(g.card_cols[2], base), s.as_str(), &style);
            s.clear();
            let _ = write!(s, "{:.2}", finite(run.score).clamp(0.0, 120.0));
            p.text(vec2(g.card_cols[3], base), s.as_str(), &style);
        }
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(DriftGlass::new(setup))
}

/// `v`, or 0 when it is not a number.
fn finite(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

/// `v` rounded to a whole number for a readout, held to 0..9999.
fn whole(v: f32) -> i64 {
    finite(v).round().clamp(0.0, 9999.0) as i64
}

/// The number of digits of `v` (at least 1), for a tabular field that fits it exactly.
fn digits(v: i64) -> u8 {
    match v.unsigned_abs() {
        0..=9 => 1,
        10..=99 => 2,
        100..=999 => 3,
        _ => 4,
    }
}

/// The cap height of `font` set at the board's `size` (em px).
fn cap_of(p: &Painter<'_>, font: FontId, size: f32) -> f32 {
    size * p.fonts().cap_ratio(font)
}

/// A part that never changes, held to the tokens' static luminance cap by its light.
fn static_ink(ink: Color) -> Color {
    let seen = ink.luminance() * ink.a.clamp(0.0, 1.0);
    if seen > STATIC_LUMA {
        ink.intensity(STATIC_LUMA / seen)
    } else {
        ink
    }
}

/// `name` trimmed, upper case, cut to the logo's name length, in `buf`.
fn upper_name<'b>(name: &str, buf: &'b mut [u8; 64]) -> &'b str {
    let mut len = 0;
    for ch in name.trim().chars().take(logo::MAX_NAME_CHARS) {
        for up in ch.to_uppercase() {
            let mut tmp = [0u8; 4];
            let enc = up.encode_utf8(&mut tmp);
            if len + enc.len() > buf.len() {
                return core::str::from_utf8(&buf[..len]).unwrap_or("");
            }
            buf[len..len + enc.len()].copy_from_slice(enc.as_bytes());
            len += enc.len();
        }
    }
    core::str::from_utf8(&buf[..len]).unwrap_or("")
}

/// A dashed line through `pts`: `dash[0]` on, `dash[1]` off, the phase running on along it.
fn dashed(p: &mut Painter<'_>, pts: &[Vec2], width: f32, color: Color, dash: [f32; 2]) {
    let period = dash[0] + dash[1];
    if !(period > 0.0 && dash[0] > 0.0) {
        return;
    }
    let mut run = 0.0;
    for seg in pts.windows(2) {
        let (a, b) = (seg[0], seg[1]);
        let len = (b - a).length();
        if !len.is_finite() || len <= 1e-3 {
            continue;
        }
        let dir = (b - a) * (1.0 / len);
        let mut s = 0.0;
        while s < len {
            let phase = (run + s) % period;
            if phase < dash[0] {
                let end = (s + dash[0] - phase).min(len);
                p.fill(&Shape::line(a + dir * s, a + dir * end, width), color);
                s = end;
            } else {
                s += period - phase;
            }
        }
        run += len;
    }
}

/// The kerb hatch at `at` on the band's edge, reaching in along `inward` (a unit vector): a box
/// with diagonal bars, as the UDSM's hatched No-Go zone.
fn kerb_hatch(p: &mut Painter<'_>, at: Vec2, inward: Vec2, color: Color) {
    let across = inward.normalize_or_zero();
    if across == Vec2::ZERO {
        return;
    }
    let along = across.perp();
    let [w, h] = KERB_BOX;
    let corner = |u: f32, v: f32| at + across * u + along * (v - h * 0.5);
    let outline = [corner(0.0, 0.0), corner(w, 0.0), corner(w, h), corner(0.0, h)];
    p.fill(
        &Shape::Polyline {
            points: &outline,
            width: 1.0,
            closed: true,
        },
        color,
    );
    let step = w / KERB_BARS as f32;
    for b in 0..KERB_BARS {
        let u = b as f32 * step;
        p.fill(&Shape::line(corner(u, h), corner(u + step, 0.0), 2.0), color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::{effective_shift_rpm, LimiterLatch, LIMITER_IN_PCT, LIMITER_OUT_PCT};

    #[test]
    fn the_steps_fill_from_the_first_stage_to_the_shift_point() {
        assert!((step_threshold(0, 0.75) - 0.75).abs() < 1e-6);
        assert!(step_threshold(STEPS - 1, 0.75) < 1.0);
        for s in 1..STEPS {
            assert!(step_threshold(s, 0.75) > step_threshold(s - 1, 0.75));
        }
    }

    /// Signals as the smoother makes them for a car with this limiter, at this rpm: the shared
    /// shift point (the tokens' 97 %) and the shared limiter latch.
    fn signals(latch: &mut LimiterLatch, limiter: f32, rpm: f32, gear: Gear) -> Signals {
        let shift_rpm = effective_shift_rpm(limiter, 0.97);
        Signals {
            max_rpm: limiter,
            limiter_rpm: limiter,
            shift_rpm,
            rpm,
            shift_fraction: if shift_rpm > 0.0 { rpm / shift_rpm } else { 0.0 },
            on_limiter: latch.update(rpm, limiter),
            gear,
            ..Signals::default()
        }
    }

    fn bar_and_palette() -> (Bar, Palette) {
        let t = Tokens::default();
        (Bar::new(&t), Palette::family(&t, "modernDigital"))
    }

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn a_step_is_held_until_the_rpm_falls_below_its_threshold_less_the_hysteresis() {
        let (mut bar, pal) = bar_and_palette();
        let mut latch = LimiterLatch::default();
        let limiter = 8000.0;
        let shift = effective_shift_rpm(limiter, 0.97);
        let fourth = step_threshold(3, pal.stages[0]) * shift;
        bar.update(
            &signals(&mut latch, limiter, fourth + 5.0, Gear::Forward(3)),
            &pal,
            0.0,
            DT,
            false,
        );
        assert_eq!(bar.steps, 4);
        // Just under the fourth step's threshold, inside the tokens' hysteresis: still four.
        bar.update(
            &signals(&mut latch, limiter, fourth - 50.0, Gear::Forward(3)),
            &pal,
            0.0,
            DT,
            false,
        );
        assert_eq!(bar.steps, 4);
        bar.update(
            &signals(&mut latch, limiter, fourth - 200.0, Gear::Forward(3)),
            &pal,
            0.0,
            DT,
            false,
        );
        assert_eq!(bar.steps, 3);
    }

    #[test]
    fn the_limiter_flash_starts_lit_and_needs_a_named_limiter() {
        let (mut bar, pal) = bar_and_palette();
        let mut latch = LimiterLatch::default();
        bar.update(
            &signals(&mut latch, 8000.0, 7990.0, Gear::Forward(3)),
            &pal,
            0.0,
            DT,
            false,
        );
        assert!(bar.limiter && bar.shift && bar.strobe_on, "{bar:?}");
        // A zero packet's limiter is not a limiter.
        let (mut bar, pal) = bar_and_palette();
        let mut latch = LimiterLatch::default();
        bar.update(
            &signals(&mut latch, 1.0, 7990.0, Gear::Forward(3)),
            &pal,
            0.0,
            DT,
            false,
        );
        assert!(!bar.limiter && !bar.shift && bar.steps == 0, "{bar:?}");
    }

    /// RL5 and RL7: two seconds held between the shift point and the limiter show the steady
    /// shift and never the limiter look.
    #[test]
    fn holding_past_the_shift_point_under_the_limiter_never_strobes() {
        let (mut bar, pal) = bar_and_palette();
        let mut latch = LimiterLatch::default();
        let limiter = 8700.0;
        let rpm = (effective_shift_rpm(limiter, 0.97) + LIMITER_IN_PCT * limiter) / 2.0;
        for i in 0..120 {
            bar.update(
                &signals(&mut latch, limiter, rpm, Gear::Forward(3)),
                &pal,
                i as f32 * DT,
                DT,
                false,
            );
            assert!(
                bar.shift && !bar.limiter && !bar.strobe_on && bar.steps == STEPS,
                "frame {i}: {bar:?}"
            );
        }
    }

    /// RL6, RL15 and RL17's drifter: at limiters from 4,500 to above 20,000 rpm, and with one
    /// gear held throughout, the limiter comes on at the shared threshold, on that frame, and it
    /// implies the shift.
    #[test]
    fn the_limiter_implies_the_shift_at_every_limiter_and_in_a_held_gear() {
        for limiter in [4500.0_f32, 7000.0, 7050.0, 8700.0, 9500.0, 12000.0, 18000.0, 20500.0] {
            let (mut bar, pal) = bar_and_palette();
            let mut latch = LimiterLatch::default();
            let shift = effective_shift_rpm(limiter, 0.97);
            assert!(shift <= LIMITER_IN_PCT * limiter);
            bar.update(
                &signals(&mut latch, limiter, shift - 300.0, Gear::Forward(2)),
                &pal,
                0.0,
                DT,
                false,
            );
            assert!(!bar.shift && !bar.limiter, "{limiter}: {bar:?}");
            bar.update(
                &signals(&mut latch, limiter, shift, Gear::Forward(2)),
                &pal,
                DT,
                DT,
                false,
            );
            assert!(bar.shift && !bar.limiter, "{limiter}: {bar:?}");
            bar.update(
                &signals(&mut latch, limiter, LIMITER_IN_PCT * limiter + 1.0, Gear::Forward(2)),
                &pal,
                2.0 * DT,
                DT,
                false,
            );
            assert!(bar.shift && bar.limiter && bar.strobe_on, "{limiter}: {bar:?}");
            // The bounce off the cut stays on the limiter; below the exit threshold it is gone.
            bar.update(
                &signals(&mut latch, limiter, 0.98 * limiter, Gear::Forward(2)),
                &pal,
                3.0 * DT,
                DT,
                false,
            );
            assert!(bar.limiter, "{limiter}: {bar:?}");
            bar.update(
                &signals(&mut latch, limiter, LIMITER_OUT_PCT * limiter - 1.0, Gear::Forward(2)),
                &pal,
                4.0 * DT,
                DT,
                false,
            );
            assert!(!bar.limiter, "{limiter}: {bar:?}");
        }
    }

    #[test]
    fn the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold() {
        crate::no_gpu::assert_follows_the_limiter_style(
            fh6_core::ClusterTheme::DriftGlass,
            DriftGlass::new,
            |dash, pal| {
                (0..COCKPIT.leds)
                    .map(|i| dash.led_color(i, COCKPIT.leds, pal))
                    .collect()
            },
        );
    }

    #[test]
    fn an_upshift_darkens_the_bar_until_the_revs_fall_below_the_shift_point() {
        let (mut bar, pal) = bar_and_palette();
        let mut latch = LimiterLatch::default();
        bar.update(
            &signals(&mut latch, 8700.0, 8690.0, Gear::Forward(3)),
            &pal,
            0.0,
            DT,
            false,
        );
        assert!(bar.limiter && bar.strobe_on);
        // The sequence's frame 42: fourth gear while the revs still read 8600.
        bar.update(
            &signals(&mut latch, 8700.0, 8600.0, Gear::Forward(4)),
            &pal,
            0.0,
            DT,
            false,
        );
        assert!(!bar.limiter && !bar.shift && bar.steps == 0, "{bar:?}");
        // Frame 43: the revs fall to 7510; the bar shows them again.
        bar.update(
            &signals(&mut latch, 8700.0, 7510.0, Gear::Forward(4)),
            &pal,
            0.0,
            DT,
            false,
        );
        assert!(!bar.held && bar.steps == 4, "{bar:?}");
        // A downshift never darkens it.
        bar.update(
            &signals(&mut latch, 8700.0, 7510.0, Gear::Forward(3)),
            &pal,
            0.0,
            DT,
            false,
        );
        assert!(!bar.held && bar.steps == 4);
    }

    #[test]
    fn digits_and_whole_numbers_are_held_to_their_fields() {
        assert_eq!(digits(0), 1);
        assert_eq!(digits(74), 2);
        assert_eq!(digits(180), 3);
        assert_eq!(whole(f32::NAN), 0);
        assert_eq!(whole(-3.0), 0);
        assert_eq!(whole(41.4), 41);
    }

    #[test]
    fn the_name_is_upper_case_and_cut() {
        let mut buf = [0u8; 64];
        assert_eq!(upper_name("  tjx  ", &mut buf), "TJX");
        let mut buf = [0u8; 64];
        let long = upper_name("a very long driver name indeed", &mut buf);
        assert_eq!(long.chars().count(), logo::MAX_NAME_CHARS);
        let mut buf = [0u8; 64];
        assert_eq!(upper_name("straße", &mut buf), "STRASSE");
    }
}
