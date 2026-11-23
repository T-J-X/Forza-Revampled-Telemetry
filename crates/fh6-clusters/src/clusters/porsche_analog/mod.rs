//! Porsche Analog (`ClusterTheme::PorscheAnalog`), catalog row 7: the Classic Analog family's
//! pattern-setter (cockpit, build #3). Brief: `spec.md`; family: `docs/design/families/classic-analog.md`.
//!
//! A Weissach chronograph for a transparent OLED: three true-black cavities under one moving
//! light, ringed in brushed titanium, with depth from stacked layers, never a lifted face colour.
//! - Rank 1: 15 lume jewels on a flat 38 × 760 px visor over the tach, and the gear (Saira
//!   Condensed 700, cap 150) in a true-black sapphire hub lens that the needle orbits.
//! - Rank 2: tabular speed (Saira Condensed 600, cap 100, no ghost 8s on an analog face) in the
//!   left satellite, 410 px from the gear, with a primary track pointer on its tick ring.
//! - Rank 3: the centre tach (`common::NeedleDial`, track mode: the shift rpm stands at 12
//!   o'clock), a primary lume dauphine needle with the facet swap and LFA afterimages.
//! - Rank 4: the right satellite: G-ball (felt force) with throttle and brake arcs.
//! - Rank 5: titanium bezels, the sunburst lobe of each face, the crest or Michroma name in the
//!   tach's dead quadrant.
//!
//! Signature moments:
//! - **Plumb line:** the jewels fill outside-in from the needle's own rpm (0 ms attack), so the
//!   centre jewel on X = 1920 lights in the frame the needle stands vertical beneath it. That
//!   jewel is a second light for the needle only: its colour runs down the dauphine's ridge
//!   while the two facets keep their G-lit / shadow split.
//! - **Limiter:** only the visor strobes (10 Hz, 50%). The hub's bearing ring holds a steady
//!   shift-colour glow (the one steady cue; it turns `warning` from rev stage 3); the gear may
//!   pulse at 2 Hz after 0.5 s on the limiter.
//! - **Gear change:** the token glyph motion plus one 60% rim flash that runs once round the
//!   bearing ring.
//! - **Sweep:** on the first IsRaceOn 0 → 1, the needle sweeps to the limiter (350 ms) and back
//!   (300 ms).
//!
//! Telemetry is native: rpm (current, idle, limiter, the shift point), gear, speed, throttle,
//! brake, smoothed G (light azimuth, parallax, G-ball) and power. The operating band is learned
//! from a fixed 64-bin wide-open-throttle power table; torque per bin is derived from that
//! power and rpm (`P / ω`), so nothing unverified is read.
//!
//! ## Zone table (cockpit, local 4K px around the anchor (1920, 1835))
//! | Zone | Element | Geometry |
//! |---|---|---|
//! | Z1 | visor | 760 × 38 at (0, −300); 15 jewels Ø26, pitch 52 (728 px span) |
//! | Z1 | hub lens + gear | sapphire R 96 at the tach centre; bearing ring R 101, 4 px; gear cap 150 |
//! | Z3 | centre tach | face R 234 at (0, −22); titanium bezel 20 px (outer R 254) |
//! | Z2 | speed satellite | face R 160 at (−410, 24), bezel 14 px; tucked 15 px behind the tach ring; digits cap 100 |
//! | Z4 | G / pedal satellite | face R 160 at (410, 24), bezel 14 px; G-ball R 70; pedal arcs R 138 |
//! | Z5 | logo zone | crest square in the tach's dead quadrant (`NeedleDial::logo_zone`) |
//!
//! The hood view (not in the catalog for this cluster) draws the same table at 0.68 so a forced
//! hood stays inside its 1760 × 400 envelope.
use crate::common::bezel::{lit_rim, on_screen, Bezel, BezelForm, BezelVariant};
use crate::common::gball::GBall;
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::needle_dial::{
    Afterimage, DialConfig, DialMode, HubStyle, LimiterCue as DialCue, Lume, NeedleDial, OperatingBand,
};
use crate::common::shift::{LimiterCue, PodShape, PodStyle};
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use core::f32::consts::TAU;
use fh6_kit::cluster::Setup;
use fh6_kit::math::{finite_or, smoothstep};
use fh6_kit::{
    deg, vec2, Align, BlendMode, Cap, Cluster, FontId, FontRole, FrameInput, Glow, Gradient, LayerOptions, Layout,
    Logo, Painter, Palette, Rect, Shadow, Shape, Signals, SpeedUnit, Spring, Stroke, TextStyle, TickRing, Tokens,
    VAlign, Vec2, View,
};

/// Jewels on the visor (catalog brief: 15, odd, so the last one is the centre jewel).
const JEWELS: u32 = 15;
/// Index of the centre jewel.
const CENTRE_JEWEL: usize = (JEWELS as usize - 1) / 2;
/// Scale of the forced hood view (553 → 376 px tall inside the 400 px hood envelope).
const HOOD_SCALE: f32 = 0.68;
/// The first-launch sweep: up and down (s).
const SWEEP_UP_S: f32 = 0.35;
/// See [`SWEEP_UP_S`].
const SWEEP_DOWN_S: f32 = 0.30;
/// The gear-change rim flash: one lap of the bearing ring (s) and its tail (radians).
const RING_RUN_S: f32 = 0.24;
/// See [`RING_RUN_S`].
const RING_TAIL: f32 = 1.1;
/// Parallax at 1.5 g (px): the hub lens floats +2, the satellites sit −4 behind the tach.
const PARALLAX_HUB: f32 = 2.0;
/// See [`PARALLAX_HUB`].
const PARALLAX_SATELLITE: f32 = -4.0;
/// Peak of each face's sunburst lobe as seen on screen (family: ≤ 20% luminance).
const SUNBURST_LEVEL: f32 = 0.13;
/// Dyno bins of the learned operating band (rpm → max power at wide-open throttle).
const DYNO_BINS: usize = 64;
/// Bins that must hold a wide-open-throttle sample before a band is shown.
const DYNO_MIN_BINS: usize = 16;
/// Wide-open throttle for the dyno.
const DYNO_THROTTLE: f32 = 0.95;
/// Below this rpm `P / ω` is too noisy to call a torque peak.
const DYNO_MIN_RPM: f32 = 1500.0;

/// The layout (local 4K px around the anchor).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    visor: Rect,
    jewel_d: f32,
    jewel_pitch: f32,
    tach: Vec2,
    tach_r: f32,
    tach_bezel: f32,
    lens_r: f32,
    ring_r: f32,
    ring_w: f32,
    gear_cap: f32,
    sat_r: f32,
    sat_bezel: f32,
    speed: Vec2,
    speed_cap: f32,
    g: Vec2,
    g_ball_r: f32,
    pedal_r: f32,
    pedal_w: f32,
}

const GEOM: Geom = Geom {
    visor: Rect {
        min: vec2(-380.0, -319.0),
        max: vec2(380.0, -281.0),
    },
    jewel_d: 26.0,
    jewel_pitch: 52.0,
    tach: vec2(0.0, -22.0),
    tach_r: 234.0,
    tach_bezel: 20.0,
    lens_r: 96.0,
    ring_r: 101.0,
    ring_w: 4.0,
    gear_cap: 150.0,
    sat_r: 160.0,
    sat_bezel: 14.0,
    speed: vec2(-410.0, 24.0),
    speed_cap: 100.0,
    g: vec2(410.0, 24.0),
    g_ball_r: 70.0,
    pedal_r: 138.0,
    pedal_w: 6.0,
};

impl Geom {
    /// The jewel centres along the visor, left to right.
    fn jewel_centers(&self) -> [Vec2; JEWELS as usize] {
        let mut out = [Vec2::ZERO; JEWELS as usize];
        let c = self.visor.center();
        let half = (JEWELS - 1) as f32 * 0.5;
        for (i, p) in out.iter_mut().enumerate() {
            *p = vec2(c.x + (i as f32 - half) * self.jewel_pitch, c.y);
        }
        out
    }
}

/// The faces this cluster sets (resolved once; a user display font replaces gear and speed).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    metric: FontId,
    label: FontId,
    wide: FontId,
    role_display: FontId,
}

/// The learned dyno: max wide-open-throttle power per rpm bin, reset when the car changes.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Dyno {
    power: [f32; DYNO_BINS],
    full_rpm: f32,
    ordinal: i32,
}

impl Dyno {
    fn new() -> Self {
        Self {
            power: [0.0; DYNO_BINS],
            full_rpm: 0.0,
            ordinal: i32::MIN,
        }
    }

    /// Records one sample; returns true when the table changed.
    fn update(&mut self, sig: &Signals, power_w: f32) -> bool {
        let full = finite_or(sig.max_rpm, 0.0);
        if sig.car_ordinal != self.ordinal || (full > 0.0 && (full - self.full_rpm).abs() > 1.0) {
            self.power = [0.0; DYNO_BINS];
            self.ordinal = sig.car_ordinal;
            self.full_rpm = full.max(0.0);
        }
        let power = finite_or(power_w, 0.0);
        if self.full_rpm <= 0.0 || sig.throttle < DYNO_THROTTLE || power <= 0.0 {
            return false;
        }
        let rpm = finite_or(sig.rpm, 0.0);
        if rpm <= 0.0 || rpm > self.full_rpm {
            return false;
        }
        let bin = ((rpm / self.full_rpm) * DYNO_BINS as f32).floor() as usize;
        let bin = bin.min(DYNO_BINS - 1);
        if power > self.power[bin] {
            self.power[bin] = power;
            return true;
        }
        false
    }

    /// The rpm at the centre of bin `i`.
    fn bin_rpm(&self, i: usize) -> f32 {
        (i as f32 + 0.5) / DYNO_BINS as f32 * self.full_rpm
    }

    /// Peak torque to peak power as limiter fractions, once enough of the curve is known.
    fn band(&self) -> Option<OperatingBand> {
        if self.full_rpm <= 0.0 || self.power.iter().filter(|p| **p > 0.0).count() < DYNO_MIN_BINS {
            return None;
        }
        let (mut best_p, mut best_t) = ((0usize, 0.0f32), (0usize, 0.0f32));
        for (i, &p) in self.power.iter().enumerate() {
            if p <= 0.0 {
                continue;
            }
            if p > best_p.1 {
                best_p = (i, p);
            }
            let rpm = self.bin_rpm(i);
            if rpm >= DYNO_MIN_RPM {
                // Torque from power and engine speed: T = P / ω.
                let torque = p / (rpm * TAU / 60.0);
                if torque > best_t.1 {
                    best_t = (i, torque);
                }
            }
        }
        (best_p.0 >= best_t.0 + 2).then(|| {
            OperatingBand::new(
                self.bin_rpm(best_t.0) / self.full_rpm,
                self.bin_rpm(best_p.0) / self.full_rpm,
            )
        })
    }
}

/// The Porsche Analog cluster.
#[derive(Debug, Clone)]
pub struct PorscheAnalog {
    faces: Faces,
    sig: Signals,
    palette: Palette,
    view: View,
    dial: NeedleDial,
    light: VirtualLight,
    parallax: Spring,
    parallax_target: f32,
    shift: ShiftLights,
    cue: LimiterCue,
    gear: HeroGear,
    speed: TabularSpeed,
    speed_pointer: Spring,
    speed_target: f32,
    ball: GBall,
    throttle: Spring,
    brake: Spring,
    dyno: Dyno,
    band: Option<OperatingBand>,
    /// Seconds into the first-launch sweep (negative: none running).
    sweep_t: f32,
    seen_off: bool,
    swept: bool,
    /// Seconds into the gear-change rim flash (negative: none running).
    ring_t: f32,
    logo: Logo,
    micro_cap: f32,
    nano_cap: f32,
    tracking: f32,
}

impl PorscheAnalog {
    /// Builds the cluster: faces and the dial in track mode.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "classicAnalog");
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 700, false).unwrap_or(display),
            speed: setup.fonts.find("Saira Condensed", 600, false).unwrap_or(display),
            metric: setup.fonts.find("Saira Condensed", 500, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        Self {
            faces,
            sig: Signals::default(),
            palette,
            view: View::Cockpit,
            dial: NeedleDial::new(t, Self::dial_config(None)),
            light: VirtualLight::new(t),
            parallax: Spring::new(t.springs.light, 0.0),
            parallax_target: 0.0,
            shift: ShiftLights::new(JEWELS),
            cue: LimiterCue::new(),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            speed_pointer: Spring::new(t.springs.needle, 0.0),
            speed_target: 0.0,
            ball: GBall::new(t),
            throttle: Spring::new(t.springs.snap, 0.0),
            brake: Spring::new(t.springs.snap, 0.0),
            dyno: Dyno::new(),
            band: None,
            sweep_t: -1.0,
            seen_off: false,
            swept: false,
            ring_t: -1.0,
            logo: Logo::default(),
            micro_cap: t.type_scale.micro_label,
            nano_cap: t.type_scale.nano,
            tracking: t.type_scale.label_tracking,
        }
    }

    /// The dial: track mode, primary lume, LFA ghosts, the cluster's own hub, no face wash (the
    /// bearing ring is the steady cue).
    fn dial_config(band: Option<OperatingBand>) -> DialConfig {
        DialConfig {
            mode: DialMode::Track,
            band,
            afterimage: Afterimage::Lfa,
            lume: Lume::Primary,
            limiter_cue: DialCue::None,
            hub: HubStyle::External,
            ..DialConfig::default()
        }
    }

    /// Full scale of the speed satellite in the display unit, and its minor tick step.
    fn speed_scale(unit: SpeedUnit) -> (f32, f32) {
        match unit {
            SpeedUnit::Mph => (240.0, 10.0),
            SpeedUnit::Kmh => (400.0, 20.0),
        }
    }

    /// The rpm the needle is asked to show: telemetry, or the first-launch sweep.
    fn needle_target(&self, sig: &Signals) -> (f32, f32) {
        if self.sweep_t < 0.0 {
            return (sig.rpm, sig.rpm_rate);
        }
        let top = sig.max_rpm.max(1.0);
        if self.sweep_t < SWEEP_UP_S {
            let k = self.sweep_t / SWEEP_UP_S;
            (top * k, top / SWEEP_UP_S)
        } else {
            let k = ((self.sweep_t - SWEEP_UP_S) / SWEEP_DOWN_S).clamp(0.0, 1.0);
            (top + (sig.rpm - top) * k, (sig.rpm - top) / SWEEP_DOWN_S)
        }
    }
}

impl Cluster for PorscheAnalog {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = finite_or(input.dt, 0.0).max(0.0);
        let sig = *input.signals;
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

        // First launch: IsRaceOn 0 -> 1 plays the sweep once.
        if !sig.race_on {
            self.seen_off = true;
        } else if self.seen_off && !self.swept {
            self.swept = true;
            self.sweep_t = 0.0;
        }
        if self.sweep_t >= 0.0 {
            self.sweep_t += dt;
            if self.sweep_t > SWEEP_UP_S + SWEEP_DOWN_S {
                self.sweep_t = -1.0;
            }
        }

        // The operating band, learned at wide-open throttle.
        if self.dyno.update(&sig, input.telemetry.power_watts) {
            let band = self.dyno.band();
            if band != self.band {
                self.band = band;
                self.dial.set_config(Self::dial_config(band));
            }
        }

        let (rpm, rate) = self.needle_target(&sig);
        let needle_sig = Signals {
            rpm,
            rpm_rate: rate,
            ..sig
        };
        self.dial.update(&needle_sig, dt);

        // The jewels follow the needle itself, so the centre jewel lights with the plumb line.
        let shown = self.dial.needle_rpm();
        let jewel_sig = Signals {
            rpm: shown,
            shift_fraction: shown / sig.shift_rpm.max(1.0),
            ..sig
        };
        self.shift
            .update(&jewel_sig, &self.palette, input.t, dt, input.reduced_flash);
        self.cue.update(self.shift.over_shift(), 0.25, dt);

        self.gear.update(sig.gear, self.cue.held(), dt);
        if self.gear.since_change() == 0.0 {
            self.ring_t = 0.0;
        } else if self.ring_t >= 0.0 {
            self.ring_t += dt;
            if self.ring_t > RING_RUN_S {
                self.ring_t = -1.0;
            }
        }

        self.light.update(sig.g_lat, dt);
        self.parallax_target = (finite_or(sig.g_lat, 0.0) / 1.5).clamp(-1.0, 1.0);
        self.parallax.update(self.parallax_target, dt);

        self.speed.update(sig.speed);
        let (full, _) = Self::speed_scale(sig.unit);
        self.speed_target = finite_or(sig.speed, 0.0).clamp(0.0, full * 1.02);
        self.speed_pointer.update(self.speed_target, dt);
        self.ball.update(&sig, dt);
        self.throttle.update(finite_or(sig.throttle, 0.0).clamp(0.0, 1.0), dt);
        self.brake.update(finite_or(sig.brake, 0.0).clamp(0.0, 1.0), dt);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        p.scoped(|p| {
            if self.view == View::Hood {
                p.scale(HOOD_SCALE);
            }
            self.draw_cluster(p, &GEOM);
        });
    }

    fn animating(&self) -> bool {
        self.dial.animating()
            || self.shift.animating()
            || self.cue.animating()
            || self.gear.animating()
            || self.ball.animating()
            || self.sweep_t >= 0.0
            || self.ring_t >= 0.0
            || !self.parallax.settled(self.parallax_target, 1e-3)
            || !self.speed_pointer.settled(self.speed_target, 0.05)
    }
}

impl PorscheAnalog {
    fn draw_cluster(&self, p: &mut Painter<'_>, g: &Geom) {
        let pal = self.palette;
        let light = self.light.angle();
        let par = self.parallax.value();
        let sat_dx = vec2(PARALLAX_SATELLITE * par, 0.0);

        // 1. The satellites (behind the tach ring, on the -4 px layer).
        let speed_c = g.speed + sat_dx;
        let g_c = g.g + sat_dx;
        let sat_bezel = Bezel::new(BezelVariant::TitaniumRing, g.sat_bezel);
        for c in [speed_c, g_c] {
            let form = BezelForm::circle(c, g.sat_r);
            tiled_bezel(p, &sat_bezel, c, g.sat_r, &pal, light);
            sat_bezel.fill_cavity(p, form, &pal);
            sunburst(p, c, g.sat_r * 0.2, g.sat_r - 4.0, light, &pal);
        }
        self.draw_speed(p, g, speed_c, &pal);
        self.draw_g(p, g, g_c, &pal);

        // 2. The centre tach: titanium ring over the satellites, the dial face, the sunburst.
        let ring = Bezel::new(BezelVariant::TitaniumRing, g.tach_bezel);
        tiled_bezel(p, &ring, g.tach, g.tach_r, &pal, light);
        self.dial.draw_face(p, g.tach, g.tach_r, &pal, light);
        sunburst(p, g.tach, g.lens_r, g.tach_r - 40.0, light, &pal);

        // Rank 5: the crest (or the brand / custom name) and the scale legend in the dead
        // quadrant, which the needle never crosses.
        let crest = self.dial.logo_zone(g.tach, g.tach_r);
        logo_zone(p, crest, &self.logo, self.faces.wide, LogoVariant::Dial, &pal);
        let legend = TextStyle::new(self.faces.label, self.nano_cap)
            .paint(pal.roles.ink_label)
            .tracking(self.tracking)
            .align(Align::Left, VAlign::CapTop);
        p.text(
            vec2(crest.min.x.max(g.tach.x + g.ring_r + 16.0), crest.max.y + 10.0),
            "1/min x1000",
            &legend,
        );

        // 3. The needle, then its second light: the centre jewel's colour down the ridge.
        self.dial.draw_needle(p, g.tach, g.tach_r, &pal, light);
        self.draw_plumb_ridge(p, g, &pal);

        // 4. The hub lens, bearing ring and gear (+2 px layer).
        let hub = g.tach + vec2(PARALLAX_HUB * par, 0.0);
        self.draw_hub(p, g, hub, light, &pal);

        // 5. The visor and its jewels (the only strobing element).
        self.draw_visor(p, g, light, &pal);
    }

    /// The speed satellite: ticks, the track pointer, tabular digits and the unit.
    fn draw_speed(&self, p: &mut Painter<'_>, g: &Geom, c: Vec2, pal: &Palette) {
        let roles = pal.roles;
        let (full, step) = Self::speed_scale(self.sig.unit);
        let start = deg(135.0);
        let sweep = deg(270.0);
        let tick_outer = g.sat_r - 8.0;
        let count = (full / step).round() as u32 + 1;
        p.fill(
            &Shape::Ticks(TickRing::new(c, tick_outer, start, sweep, count).minor(10.0, 2.0)),
            roles.ink_muted,
        );
        let majors = (full / (step * 2.0)).round() as u32 + 1;
        p.fill(
            &Shape::Ticks(TickRing::new(c, tick_outer, start, sweep, majors).minor(20.0, 3.0)),
            roles.ink,
        );
        p.fill(
            &Shape::arc(c, tick_outer + 2.0, p.device_px(), start, sweep, Cap::Butt),
            roles.hairline,
        );

        // Track pointer: a primary lume wedge riding just inside the chapter ring.
        let a = start + sweep * (self.speed_pointer.value() / full).clamp(0.0, 1.02);
        let dir = Vec2::from_angle(a);
        let n = dir.perp();
        let tip = c + dir * (tick_outer - 24.0);
        let base = c + dir * (tick_outer + 1.0);
        let pts = [tip, base + n * 8.0, base - n * 8.0];
        p.shadow(
            &Shape::Polygon { points: &pts },
            Shadow::new(
                -Vec2::from_angle(self.light.angle()) * 2.0,
                1.5,
                roles.oled_black.with_alpha(0.5),
            ),
        );
        p.layer(LayerOptions::bloom(), |p| {
            p.fill(&Shape::Polygon { points: &pts }, pal.primary_text);
        });

        // Rank 2: tabular digits (no ghost 8s on an analog face), the unit under them.
        let centre = c + vec2(0.0, -10.0);
        let style = TextStyle::new(self.faces.speed, g.speed_cap)
            .paint(roles.ink)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        // Crisp, not bloomed: the gear keeps the brightest halo-free white.
        p.number(centre, self.speed.value(), 3, &style, None);
        let unit = TextStyle::new(self.faces.label, self.micro_cap)
            .paint(roles.ink_label)
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapTop);
        p.text(c + vec2(0.0, g.speed_cap * 0.5 + 12.0), self.sig.unit.label(), &unit);
    }

    /// The G / pedal satellite: throttle (left) and brake (right) arcs round the G-ball.
    fn draw_g(&self, p: &mut Painter<'_>, g: &Geom, c: Vec2, pal: &Palette) {
        let roles = pal.roles;
        // Arcs rise from 7:30 to 10:30 (throttle) and 4:30 to 1:30 (brake).
        let span = deg(90.0);
        let thr = (deg(135.0), span);
        let brk = (deg(45.0), -span);
        for (start, sweep) in [thr, brk] {
            p.fill(
                &Shape::arc(c, g.pedal_r, g.pedal_w, start, sweep, Cap::Round),
                roles.ink.with_alpha(on_screen(0.07)),
            );
        }
        let t = self.throttle.value();
        if t > 0.005 {
            p.fill(
                &Shape::arc(c, g.pedal_r, g.pedal_w, thr.0, thr.1 * t, Cap::Round),
                roles.ink.fade(0.75),
            );
        }
        let b = self.brake.value();
        if b > 0.005 {
            p.fill(
                &Shape::arc(c, g.pedal_r, g.pedal_w, brk.0, brk.1 * b, Cap::Round),
                roles.warning,
            );
        }
        let label = TextStyle::new(self.faces.label, self.nano_cap)
            .paint(roles.ink_label)
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(c + vec2(-g.pedal_r + 30.0, 0.0), "THR", &label);
        p.text(c + vec2(g.pedal_r - 30.0, 0.0), "BRK", &label);
        self.ball.draw(
            p,
            c + vec2(0.0, -20.0),
            g.g_ball_r,
            pal,
            self.faces.metric,
            self.faces.label,
        );
    }

    /// The centre jewel as a second light on the needle: its colour runs down the ridge when it
    /// is lit and the needle stands near vertical (a steady reflection; only the visor strobes).
    fn draw_plumb_ridge(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        if !(self.shift.over_shift() || self.shift.color_of(CENTRE_JEWEL, pal).is_some()) {
            return;
        }
        let a = self.dial.needle_angle();
        let off = (a - deg(270.0)).rem_euclid(TAU);
        let off = off.min(TAU - off);
        let k = (-(off / deg(7.0)).powi(2)).exp();
        if k < 0.01 {
            return;
        }
        let dir = Vec2::from_angle(a);
        let len = g.tach_r * 0.92;
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            p.fill(
                &Shape::Line {
                    a: g.tach + dir * (g.ring_r + 4.0),
                    b: g.tach + dir * (len - 6.0),
                    width_a: 2.0,
                    width_b: 1.0,
                    cap: Cap::Round,
                },
                pal.shift.with_alpha(0.85 * k),
            );
        });
    }

    /// The hollow hub: a true-black sapphire lens over the pivot, its bearing ring (stage 3 and
    /// limiter cue), the gear and the gear-change rim flash.
    fn draw_hub(&self, p: &mut Painter<'_>, g: &Geom, c: Vec2, light: f32, pal: &Palette) {
        let roles = pal.roles;
        let l = Vec2::from_angle(light);
        let lens = Shape::circle(c, g.lens_r);
        p.shadow(
            &Shape::circle(c, g.ring_r + g.ring_w * 0.5),
            Shadow::new(-l * 4.0, 4.0, roles.oled_black.with_alpha(0.7)),
        );
        p.fill(&Shape::circle(c, g.ring_r + g.ring_w * 0.5), roles.oled_black);
        p.fill(&lens, roles.oled_black);

        // Bearing ring: hairline at rest, warning from stage 3, the shift colour with a steady
        // glow on the limiter (the one steady cue).
        let held = self.cue.level();
        let ring_color = roles
            .hairline
            .lerp(roles.warning, self.dial.hub_heat())
            .lerp(pal.shift, held);
        let ring = Shape::ring(c, g.ring_r, g.ring_w);
        if held > 0.01 {
            p.glow(&ring, pal.shift, Glow::new(8.0, 0.55 * held));
            p.layer(LayerOptions::bloom(), |p| p.fill(&ring, ring_color));
        } else {
            p.fill(&ring, ring_color);
        }
        p.stroke(
            &Shape::circle(c, g.ring_r + g.ring_w * 0.5 + 1.0),
            lit_rim(c, light, roles.rim_specular, roles.hairline.with_alpha(0.05)),
            Stroke::rim_px(1.0),
        );
        p.stroke(
            &lens,
            lit_rim(
                c,
                light + deg(180.0),
                roles.rim_specular.with_alpha(0.45),
                roles.hairline.with_alpha(0.0),
            ),
            Stroke::rim_px(1.0),
        );

        // Rank 1: the gear, clipped to the lens so the 1.12 / 24 px entry never reaches the
        // ring. It blooms softly on the limiter, with the optional 2 Hz pulse.
        p.scoped(|p| {
            p.clip(
                Rect::from_center_size(c, Vec2::splat(g.lens_r * 2.0 - 4.0)),
                g.lens_r - 2.0,
            );
            self.gear.draw(p, c, self.faces.gear, g.gear_cap, pal);
            if held > 0.01 {
                let k = held * (0.6 + 0.4 * self.gear.pulse());
                p.layer(LayerOptions::bloom(), |p| {
                    let col = self.gear.color(pal).fade(0.35 * k);
                    self.gear.draw_with(p, c, self.faces.gear, g.gear_cap, col);
                });
            }
        });

        // Domed sapphire: a tapered crescent toward the light and a weak counter-crescent.
        for (mid, alpha) in [(light, 0.22), (light + deg(180.0), 0.07)] {
            let half = deg(30.0);
            let paint = Gradient::conic(c, mid - half - 0.01)
                .stop(0.0, roles.rim_specular.with_alpha(0.0))
                .stop((half + 0.01) / TAU, roles.rim_specular.with_alpha(alpha))
                .stop((2.0 * half + 0.01) / TAU, roles.rim_specular.with_alpha(0.0));
            p.fill(
                &Shape::arc(c, g.lens_r - 7.0, 3.0, mid - half, 2.0 * half, Cap::Butt),
                paint,
            );
        }

        // Gear change: one 60% flash that runs once round the bearing ring from 12 o'clock.
        if self.ring_t >= 0.0 {
            let k = (self.ring_t / RING_RUN_S).clamp(0.0, 1.0);
            let head = deg(-90.0) + TAU * k;
            let tail = RING_TAIL.min(TAU * k + 0.05);
            let fade = 1.0 - smoothstep(0.8, 1.0, k);
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                p.fill(
                    &Shape::arc(c, g.ring_r, g.ring_w + 1.0, head - tail, tail, Cap::Butt),
                    Gradient::conic(c, head - tail)
                        .stop(0.0, roles.ink.with_alpha(0.0))
                        .stop(tail / TAU, roles.ink.with_alpha(0.6 * fade)),
                );
            });
        }
    }

    /// The flat visor and its 15 jewels.
    fn draw_visor(&self, p: &mut Painter<'_>, g: &Geom, light: f32, pal: &Palette) {
        let roles = pal.roles;
        let r = g.visor.height() * 0.5;
        let visor = Shape::round_rect(g.visor, r);
        p.fill(&visor, roles.oled_black);
        // A machined top edge: the 1 px rim lit from above, falling off along the strip.
        let l = Vec2::from_angle(light);
        let c = g.visor.center();
        p.stroke(
            &visor,
            Gradient::linear(
                c + vec2(l.x * g.visor.width() * 0.5, -r),
                c + vec2(-l.x * g.visor.width() * 0.5, r),
            )
            .stop(0.0, roles.rim_specular.with_alpha(0.32))
            .stop(0.5, roles.hairline.with_alpha(0.10))
            .stop(1.0, roles.hairline.with_alpha(0.03)),
            Stroke::rim_px(1.0),
        );
        let centers = g.jewel_centers();
        self.shift.draw_at(
            p,
            &centers,
            Vec2::splat(g.jewel_d),
            pal,
            &PodStyle {
                glow_sigma: 6.0,
                glow: 0.5,
                unlit_alpha: 1.0 / 255.0,
                unlit_rim: 0.03,
                ..PodStyle::default().with_shape(PodShape::Jewel)
            },
        );
        // Each jewel sits in a polished bezel ring that catches the light.
        for jc in centers {
            p.stroke(
                &Shape::circle(jc, g.jewel_d * 0.5 + 2.0),
                lit_rim(
                    jc,
                    light,
                    roles.rim_specular.with_alpha(0.28),
                    roles.hairline.with_alpha(0.02),
                ),
                Stroke::rim_px(1.0),
            );
        }
    }
}

/// The face's sunburst finish: it shows only as an anisotropic lobe along the light axis (and
/// a weaker one opposite), at most [`SUNBURST_LEVEL`] on screen, swinging with lateral G.
fn sunburst(p: &mut Painter<'_>, c: Vec2, r_in: f32, r_out: f32, light: f32, pal: &Palette) {
    let ink = pal.roles.ink;
    let peak = on_screen(SUNBURST_LEVEL);
    let w = (r_out - r_in).max(0.0);
    let r = r_in + w * 0.5;
    // Two narrow wedges (±25°) instead of a full annulus: the same look at a fraction of the
    // pixels (each lobe is a conic ramp to its peak on the light axis and back).
    let half = deg(25.0);
    for (axis, level) in [(light, peak), (light + deg(180.0), peak * 0.45)] {
        let from = axis - half;
        let mid = half / TAU;
        let paint = Gradient::conic(c, from)
            .stop(0.0, ink.with_alpha(0.0))
            .stop(mid * 0.55, ink.with_alpha(level * 0.3))
            .stop(mid, ink.with_alpha(level))
            .stop(mid * 1.45, ink.with_alpha(level * 0.3))
            .stop(mid * 2.0, ink.with_alpha(0.0));
        p.fill(&Shape::arc(c, r, w, from, half * 2.0, Cap::Butt), paint);
    }
}

/// Horizontal strips the tiled bezel is cut into.
const BEZEL_STRIPS: usize = 10;

/// Draws a titanium ring through clip tiles that cover only its annulus. The kit trims each
/// quad to the clip, so the ring's ten full-disc passes cost the annulus instead of the whole
/// disc (0.21 → about 0.12 ms for the three rings at 4K). Tile edges sit on whole local px.
fn tiled_bezel(p: &mut Painter<'_>, bezel: &Bezel, c: Vec2, r: f32, pal: &Palette, light: f32) {
    let form = BezelForm::circle(c, r);
    let r_in = r - 2.0;
    let r_out = r + bezel.width + 3.0;
    let h = 2.0 * r_out / BEZEL_STRIPS as f32;
    let snap = |v: f32| v.round();
    for i in 0..BEZEL_STRIPS {
        let y0 = -r_out + h * i as f32;
        let y1 = y0 + h;
        let near = if y0 <= 0.0 && y1 >= 0.0 {
            0.0
        } else {
            y0.abs().min(y1.abs())
        };
        let far = y0.abs().max(y1.abs());
        let xo = (r_out * r_out - near * near).max(0.0).sqrt() + 1.0;
        let xi = if far < r_in {
            (r_in * r_in - far * far).sqrt()
        } else {
            0.0
        };
        let (top, bottom) = (snap(c.y + y0), snap(c.y + y1));
        let mut tile = |x0: f32, x1: f32| {
            p.scoped(|p| {
                p.clip(Rect::from_points(vec2(snap(x0), top), vec2(snap(x1), bottom)), 0.0);
                bezel.draw(p, form, pal, light);
            });
        };
        if xi <= 1.0 {
            tile(c.x - xo, c.x + xo);
        } else {
            tile(c.x - xo, c.x - xi);
            tile(c.x + xi, c.x + xo);
        }
    }
}
/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(PorscheAnalog::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::needle_dial::DialScale;

    fn sig(rpm: f32) -> Signals {
        Signals {
            race_on: true,
            rpm,
            max_rpm: 8700.0,
            idle_rpm: 900.0,
            shift_rpm: 8700.0 * 0.97,
            shift_fraction: rpm / (8700.0 * 0.97),
            ..Signals::default()
        }
    }

    #[test]
    fn layout_stays_inside_the_cockpit_envelope() {
        let t = Tokens::default();
        let env = t.layout.cockpit_envelope;
        let g = &GEOM;
        assert!(env.contains(g.visor.min) && env.contains(g.visor.max), "visor");
        let outer = g.tach_r + g.tach_bezel;
        let tach = Rect::from_center_size(g.tach, Vec2::splat(outer * 2.0));
        assert!(env.contains(tach.min) && env.contains(tach.max), "tach {tach:?}");
        assert!(tach.min.y >= g.visor.max.y + 2.0, "the visor clears the tach ring");
        for c in [g.speed, g.g] {
            // Satellites plus their 4 px parallax.
            let r = g.sat_r + g.sat_bezel + 4.0;
            let b = Rect::from_center_size(c, Vec2::splat(r * 2.0));
            assert!(env.contains(b.min) && env.contains(b.max), "satellite {b:?}");
            // Tucked behind the tach ring by 10..20 px.
            let overlap = outer + g.sat_r + g.sat_bezel - (c - g.tach).length();
            assert!((10.0..=20.0).contains(&overlap), "overlap {overlap}");
        }
        // Z2: the speed digits sit at most 420 px from the gear.
        assert!((g.speed - g.tach).length() <= 420.0);
        // The strobing strip is <= 42 px tall and spans >= 720 px.
        assert!(g.visor.height() <= 42.0);
        let j = g.jewel_centers();
        assert!(j[JEWELS as usize - 1].x - j[0].x >= 720.0);
        assert!(j.iter().all(|c| g.visor.contains(*c + Vec2::splat(g.jewel_d * 0.5))));
        assert_eq!(j[CENTRE_JEWEL].x, 0.0, "the centre jewel stands on X = 1920");
        // The speed digits fit inside the satellite's tick ring.
        let cells = 3.0 * 0.6 * g.speed_cap / 0.7;
        assert!(cells * 0.5 < g.sat_r - 8.0 - 20.0 + 6.0, "digits {cells}");
        // The G-ball readout stays inside its face.
        let base = GBall::readout_baseline(g.g + vec2(0.0, -20.0), g.g_ball_r, t.type_scale.metric_secondary);
        assert!(base.y - g.g.y < g.sat_r - 30.0);
    }

    #[test]
    fn the_hood_scale_fits_the_hood_envelope() {
        let t = Tokens::default();
        let env = t.layout.hood_envelope;
        let r = GEOM.sat_r + GEOM.sat_bezel + 4.0;
        let min = vec2(GEOM.speed.x - r, GEOM.visor.min.y) * HOOD_SCALE;
        let max = vec2(GEOM.g.x + r, GEOM.tach.y + GEOM.tach_r + GEOM.tach_bezel) * HOOD_SCALE;
        assert!(env.contains(min) && env.contains(max), "{min:?} {max:?} in {env:?}");
    }

    #[test]
    fn the_shift_rpm_stands_at_twelve() {
        let s = DialScale::new(DialMode::Track, 8700.0, 8700.0 * 0.97);
        let a = s.angle(8700.0 * 0.97);
        assert!((a - deg(270.0)).abs() < 1e-3);
    }

    #[test]
    fn dyno_learns_peak_torque_below_peak_power() {
        let mut d = Dyno::new();
        let mut rpm: f32 = 1000.0;
        while rpm < 8600.0 {
            // A curve with peak torque near 5000 rpm and peak power near 7200 rpm.
            let x = rpm / 8700.0;
            let torque = 520.0 * (1.0 - (x - 0.57).powi(2) * 2.2);
            let power = torque * rpm * TAU / 60.0;
            let s = Signals {
                throttle: 1.0,
                car_ordinal: 7,
                ..sig(rpm)
            };
            d.update(&s, power);
            rpm += 60.0;
        }
        let band = d.band().expect("a band after a full pull");
        assert!((0.5..0.65).contains(&band.from), "{band:?}");
        assert!(band.to > band.from + 0.1, "{band:?}");
        // A new car resets the table.
        let other = Signals {
            throttle: 1.0,
            car_ordinal: 8,
            ..sig(3000.0)
        };
        d.update(&other, 100_000.0);
        assert!(d.band().is_none());
    }

    #[test]
    fn dyno_ignores_part_throttle_and_bad_values() {
        let mut d = Dyno::new();
        let s = Signals {
            throttle: 0.5,
            ..sig(5000.0)
        };
        assert!(!d.update(&s, 200_000.0));
        let wot = Signals {
            throttle: 1.0,
            ..sig(5000.0)
        };
        assert!(!d.update(&wot, f32::NAN));
        assert!(!d.update(&wot, -5.0));
        assert!(d.update(&wot, 200_000.0));
    }
}
