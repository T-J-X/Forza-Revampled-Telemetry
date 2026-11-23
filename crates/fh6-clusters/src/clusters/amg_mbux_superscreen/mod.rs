//! AMG MBUX Superscreen (`ClusterTheme::AmgMbuxSuperscreen`), catalog row 4: Modern Digital 2027,
//! cockpit, build #9. **Built as the Mercedes-AMG "Supersport" driver display** (TJX drives a 2026
//! Mercedes and uses Supersport daily; the catalog's invented superscreen concept was dropped:
//! see `REFERENCES.md` and `HANDOVER.md`).
//!
//! What makes it Supersport, and how it is drawn:
//! - **The tunnel to an artificial horizon:** a glossy 3D tunnel, rendered in Blender (carbon
//!   floor from a ComfyUI plate, arched light ribs, floor light strips, a glow at the far end),
//!   tinted with the drive-program colour (the palette's primary) and added on true black; floor
//!   scan lines scroll towards the driver with the road speed.
//! - **The mirrored horizontal rev scale on the horizon:** `8 6 4 2 1 | 1 2 4 6 8` (× 1000/min)
//!   outwards from the centre, ticks every 500 rpm, the redline segment (the car's shift rpm to
//!   its limiter) in red at both outer ends, `x1000/min` under the ends.
//! - **The rev light:** a glowing orange light standing on the scale at the engine speed on both
//!   sides, a fan of streaks leaning into the tunnel; it turns red at the shift rpm. A brighter
//!   fill runs along the scale up to it.
//! - **The centre panel:** a Blender gloss-glass panel on the horizon between the two rev lights,
//!   showing the gear display (one of Supersport's swipeable centre contents), labelled "Gear".
//! - **Shiftlight:** from the shift rpm an upshift chevron pair glows over the panel; at the
//!   limiter the chevrons, the rev lights and the redline flash (10 Hz, 50% duty, after a 100 ms
//!   hold; a breath in reduced-flash mode).
//! - **Speed on top:** digital speed at the top centre, its unit underneath.
//! - **The side arcs:** torque (derived: power ÷ engine speed) on the left wall, power on the
//!   right, the scale top auto-ranging to the session's peak, 0 and the unit at the bottom.
//! - **The bottom band:** boost on the left, throttle and brake bars on the right (where the
//!   POWER/CHARGE pair sits), the logo zone at the centre (the car's logo or custom name, never an
//!   AMG mark drawn here).
//!
//! Elements float on true black (no backing panel), as the real display composes them.
//! Telemetry is native and verified: rpm (current, idle, limiter), the shift rpm, gear, speed,
//! power, boost, throttle, brake, lateral G (the virtual light on the panel's edge). No map, no
//! navigation.
//!
//! # Zone table (local 4K px around the anchor; cockpit anchor (1920, 1835))
//!
//! | Zone | Element | Cockpit |
//! |---|---|---|
//! | — | tunnel (Blender) | (−700, −300)–(700, 150), horizon y −40 |
//! | Z2 | speed · unit | cap 84 at (0, −250) · cap 18, top y −198 |
//! | Z1 | centre panel · gear | 300 × 100 r 18 at (0, −40) · gear cap 76 |
//! | Z3 | rev scale · rev lights | y −40, \|x\| 170..640, numerals above (cap 26) |
//! | Z1 | Shiftlight chevrons | (0, −118) |
//! | Z4 | side arcs | x ±(610..650), y 80..−230 |
//! | Z4 | bottom band | boost x −640..−380, throttle/brake x 380..640, y 186..212; logo (−110, 168)–(110, 208) |
//!
//! The hood view (forced only; the hood default is `Gt7HoodPro`) draws the same layout at 70%.
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::race::draw_fixed;
use crate::common::shift::LimiterCue;
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use fh6_kit::cluster::Setup;
use fh6_kit::{
    vec2, Align, BlendMode, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gradient, ImageId, ImagePaint,
    LayerOptions, Layout, Logo, Painter, Palette, Rect, Shape, Signals, Smoothed, SpeedUnit, Spring, TextStyle, Tokens,
    VAlign, Vec2, View,
};

// ---------------------------------------------------------------------------------------------
// Geometry (local 4K px, anchor-relative, y down). `TUNNEL`, `HORIZON_Y` and `PANEL` must match
// the asset-forge recipe (`tools/asset-forge/src/recipes/amg_mbux_superscreen.rs`).

/// The screen: one wide rounded-corner display the tunnel render fills, and the horizon (the
/// vanishing point's y).
const TUNNEL: Rect = Rect {
    min: vec2(-708.0, -312.0),
    max: vec2(708.0, 234.0),
};
const SCREEN_R: f32 = 40.0;
/// The whole envelope (the cover-glass render covers it).
const ENVELOPE: Rect = Rect {
    min: vec2(-720.0, -320.0),
    max: vec2(720.0, 240.0),
};
const HORIZON_Y: f32 = -40.0;
/// The centre panel on the horizon (Blender piano black, holding the gear) and its render margin.
const PANEL: Rect = Rect {
    min: vec2(-150.0, -90.0),
    max: vec2(150.0, 10.0),
};
const PANEL_MARGIN: f32 = 10.0;
const GEAR_CAP: f32 = 80.0;
const PANEL_LABEL_Y: f32 = 24.0;
/// The rev scale: inner and outer |x| (0 rpm and the limiter), numeral cap, label caps.
const SCALE_X: [f32; 2] = [170.0, 585.0];
const NUMERAL_CAP: f32 = 26.0;
const SMALL_CAP: f32 = 15.0;
/// The rev light: wall height (above + below the line) and width (px).
const WALL_H: f32 = 150.0;
const WALL_W: f32 = 56.0;
/// The "Gear" label's hairlines.
const LABEL_RULE: f32 = 120.0;
/// Speed (cap middle) and its unit (cap top).
const SPEED_C: Vec2 = vec2(0.0, -250.0);
const SPEED_CAP: f32 = 72.0;
/// The speed's hairline rails (|x| from, to).
const RAIL_X: [f32; 2] = [90.0, 420.0];
const UNIT_Y: f32 = -198.0;
const UNIT_CAP: f32 = 18.0;
/// The speed's synthetic oblique.
const SPEED_SLANT: f32 = 0.14;
/// The Shiftlight chevrons' centre, half width and pitch.
const CHEVRON_C: Vec2 = vec2(0.0, -120.0);
const CHEVRON_W: f32 = 55.0;
const CHEVRON_PITCH: f32 = 16.0;
/// The side arcs: bottom and top y, the |x| at the ends and the bulge at mid height.
const ARC_Y: [f32; 2] = [80.0, -230.0];
const ARC_X: f32 = 640.0;
const ARC_BULGE: f32 = 28.0;
const ARC_POINTS: usize = 25;
/// The bottom band.
const BAND_Y: f32 = 210.0;
const BAND_STRIP_Y: f32 = 172.0;
const BAND_STRIP_HALF: f32 = 450.0;
const BAND_LABEL_CAP: f32 = 16.0;
const SEGMENTS: usize = 16;
const SEG_GAP: f32 = 2.0;
const BOOST_X: [f32; 2] = [-640.0, -380.0];
const PEDAL_X: [[f32; 2]; 2] = [[330.0, 470.0], [510.0, 640.0]];
const LOGO: Rect = Rect {
    min: vec2(-110.0, 180.0),
    max: vec2(110.0, 220.0),
};
/// The hood view draws the cockpit layout at this scale.
const HOOD_SCALE: f32 = 0.7;
const HOOD_SHIFT: Vec2 = vec2(0.0, 8.0);
/// OLED care: every layer orbits by at most this much (px) over minutes.
const ORBIT_PX: Vec2 = vec2(3.0, 2.0);
const ORBIT_S: [f32; 2] = [240.0, 170.0];

// ---------------------------------------------------------------------------------------------
// Look and motion.

/// The tunnel light's gain (its electric blue is rendered in; full strength).
const TUNNEL_GAIN: f32 = 0.85;
/// Supersport's electric blue (sRGB) for the vector light on the tunnel.
const BLUE: [u8; 3] = [64, 150, 255];
/// Floor scan lines: eye height (m), focal length (local px), half width (m), spacing (m),
/// nearest and farthest depth (m), scroll (tunnel m per road m).
const EYE_M: f32 = 0.7;
const FOCAL_PX: f32 = 622.0;
const HALF_W_M: f32 = 5.5;
const SCAN_STEP_M: f32 = 2.4;
const SCAN_Z: [f32; 2] = [2.4, 40.0];
const SCAN_RATE: f32 = 0.35;
/// The scan lines' drift when parked (tunnel m/s).
const SCAN_IDLE: f32 = 0.05;
/// The limiter: rpm share of the limiter that counts as "on it", strobe hold.
const LIMITER_AT: f32 = 0.985;
const STROBE_HOLD_S: f32 = 0.1;
/// The redline colour blends in over this many rpm below the shift point.
const HOT_BAND_RPM: f32 = 1500.0;
/// The lit scale turns from white through amber to red over this share before the shift rpm.
const SCALE_HOT: f32 = 0.15;
/// Side-arc scales: smallest top, rounding step.
const ARC_MIN_TOP: f32 = 300.0;
const ARC_STEP: f32 = 50.0;
/// Boost bar full scale (psi).
const BOOST_FULL_PSI: f32 = 30.0;

/// The faces this cluster sets.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    speed: FontId,
    gear: FontId,
    numeral: FontId,
    label: FontId,
    wide: FontId,
    logo: FontId,
    role_display: FontId,
}

/// The Blender assets (optional).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Art {
    tunnel: Option<ImageId>,
    panel: Option<ImageId>,
    glass: Option<ImageId>,
}

/// The AMG Supersport cluster.
#[derive(Debug, Clone)]
pub struct AmgMbuxSuperscreen {
    faces: Faces,
    sig: Signals,
    palette: Palette,
    view: View,
    logo: Logo,
    art: Art,
    light: VirtualLight,
    rev: Spring,
    rev_target: f32,
    limiter: LimiterCue,
    shift_cue: Spring,
    gear: HeroGear,
    speed: TabularSpeed,
    power_w: Smoothed<f32>,
    rpm: Smoothed<f32>,
    boost_psi: Smoothed<f32>,
    throttle: Spring,
    brake: Spring,
    /// Session peaks for the side arcs' auto-ranging scales (watts, newton-metres).
    peak_power_w: f32,
    peak_torque_nm: f32,
    /// Floor scan phase (tunnel metres, wrapped to the step).
    scan: f32,
    reduced_flash: bool,
    t: f32,
    tracking: f32,
    orbit: Vec2,
}

impl AmgMbuxSuperscreen {
    /// Builds the cluster: faces and the Blender assets.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "modernDigital");
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            speed: setup.fonts.find("Exo 2", 700, false).unwrap_or(display),
            gear: setup.fonts.find("Saira", 500, false).unwrap_or(display),
            numeral: setup.fonts.find("Saira", 300, false).unwrap_or(text),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            logo: setup.fonts.find("Saira Condensed", 800, false).unwrap_or(display),
            role_display: display,
        };
        let art = Art {
            tunnel: load_asset(setup, "tunnel.png"),
            panel: load_asset(setup, "centre_panel.png"),
            glass: load_asset(setup, "cover_glass.png"),
        };
        Self {
            faces,
            sig: Signals::default(),
            palette,
            view: View::Cockpit,
            logo: Logo::default(),
            art,
            light: VirtualLight::new(t),
            rev: Spring::new(t.springs.ribbon, 0.0),
            rev_target: 0.0,
            limiter: LimiterCue::new(),
            shift_cue: Spring::new(t.springs.snap, 0.0),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            power_w: Smoothed::new(0.0, 0.12),
            rpm: Smoothed::new(0.0, 0.12),
            boost_psi: Smoothed::new(0.0, 0.12),
            throttle: Spring::new(t.springs.snap, 0.0),
            brake: Spring::new(t.springs.snap, 0.0),
            peak_power_w: 0.0,
            peak_torque_nm: 0.0,
            scan: 0.0,
            reduced_flash: false,
            t: 0.0,
            tracking: t.type_scale.label_tracking,
            orbit: Vec2::ZERO,
        }
    }

    /// The rev scale position of `rpm` as a share of the limiter (0 at the centre).
    fn rev_share(rpm: f32, max_rpm: f32) -> f32 {
        let s = rpm / max_rpm.max(1.0);
        if s.is_finite() {
            s.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// |x| on the scale for a share of the limiter.
    fn scale_x(share: f32) -> f32 {
        SCALE_X[0] + (SCALE_X[1] - SCALE_X[0]) * share.clamp(0.0, 1.0)
    }

    /// True on the limiter.
    fn on_limiter(sig: &Signals) -> bool {
        sig.max_rpm > 0.0 && sig.rpm >= sig.max_rpm * LIMITER_AT
    }

    /// The strobe phase at the limiter (1 on, 0 off; a breath in reduced-flash mode).
    fn strobe(&self) -> f32 {
        if self.limiter.level() <= 0.0 {
            return 1.0;
        }
        let t = self.limiter.held() - STROBE_HOLD_S;
        if t < 0.0 {
            return 1.0;
        }
        if self.reduced_flash {
            0.6 + 0.4 * (t * core::f32::consts::TAU).cos()
        } else if (t * 10.0).fract() < 0.5 {
            1.0
        } else {
            0.0
        }
    }

    /// The rev light's colour: amber, turning red over the last [`HOT_BAND_RPM`] before the shift
    /// rpm.
    fn rev_color(&self, pal: &Palette) -> Color {
        let shift = self.sig.shift_rpm.max(1.0);
        let k = ((self.sig.rpm - (shift - HOT_BAND_RPM)) / HOT_BAND_RPM).clamp(0.0, 1.0);
        let k = if k.is_finite() { k } else { 0.0 };
        pal.roles.caution.lerp(pal.roles.warning, k * k * (3.0 - 2.0 * k))
    }

    /// The auto-ranging top of a side-arc scale.
    fn arc_top(peak: f32) -> f32 {
        let p = if peak.is_finite() { peak } else { 0.0 };
        ((p / ARC_STEP).ceil() * ARC_STEP).max(ARC_MIN_TOP)
    }
}

impl Cluster for AmgMbuxSuperscreen {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = input.dt.max(0.0);
        let sig = *input.signals;
        self.sig = sig;
        self.palette = *input.palette;
        self.view = input.view;
        self.reduced_flash = input.reduced_flash;
        self.t = finite(input.t);
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
        self.faces.wide = input.fonts.wide;
        if input.fonts.display != self.faces.role_display {
            self.faces.speed = input.fonts.display;
            self.faces.gear = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }
        let tau = core::f32::consts::TAU;
        self.orbit = vec2(
            (self.t * tau / ORBIT_S[0]).sin() * ORBIT_PX.x,
            (self.t * tau / ORBIT_S[1]).sin() * ORBIT_PX.y,
        );

        self.light.update(sig.g_lat, dt);
        self.rev_target = Self::rev_share(sig.rpm, sig.max_rpm);
        self.rev
            .update_tracking(self.rev_target, sig.rpm_rate / sig.max_rpm.max(1.0), dt);
        self.limiter.update(Self::on_limiter(&sig), 0.06, dt);
        let over = sig.shift_rpm > 0.0 && sig.rpm >= sig.shift_rpm;
        self.shift_cue.update(if over { 1.0 } else { 0.0 }, dt);
        self.gear.update(sig.gear, self.limiter.held(), dt);
        self.speed.update(sig.speed);

        let tel = input.telemetry;
        let power = finite(tel.power_watts).max(0.0);
        self.power_w.update(power, dt);
        self.rpm.update(finite(sig.rpm).max(0.0), dt);
        self.boost_psi.update(finite(tel.boost_psi), dt);
        self.throttle.update(finite(sig.throttle), dt);
        self.brake.update(finite(sig.brake), dt);
        self.peak_power_w = self.peak_power_w.max(self.power_w.value());
        self.peak_torque_nm = self.peak_torque_nm.max(self.torque_nm());

        let v = finite(sig.speed_ms).max(0.0);
        // A slow drift even when parked, so no floor line ever sits still (OLED care).
        self.scan = (self.scan + (v * SCAN_RATE + SCAN_IDLE) * dt).rem_euclid(SCAN_STEP_M);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        match self.view {
            View::Hood => p.scoped(|p| {
                p.translate(HOOD_SHIFT);
                p.scale(HOOD_SCALE);
                self.draw_all(p);
            }),
            View::Cockpit | View::Chase => self.draw_all(p),
        }
    }

    fn animating(&self) -> bool {
        self.limiter.animating()
            || self.limiter.level() > 0.0
            || self.gear.animating()
            || !self.rev.settled(self.rev_target, 1e-3)
            || !self
                .shift_cue
                .settled(if self.shift_cue.value() > 0.5 { 1.0 } else { 0.0 }, 1e-3)
            || !self.throttle.settled(self.sig.throttle, 1e-3)
            || !self.brake.settled(self.sig.brake, 1e-3)
            || self.sig.speed_ms > 0.5
    }
}

impl AmgMbuxSuperscreen {
    /// Torque derived from power and engine speed (N·m).
    fn torque_nm(&self) -> f32 {
        let rpm = self.rpm.value();
        if rpm > 300.0 {
            self.power_w.value() / (rpm * core::f32::consts::TAU / 60.0)
        } else {
            0.0
        }
    }

    /// Everything, in cockpit coordinates, orbiting by a few px for OLED care.
    fn draw_all(&self, p: &mut Painter<'_>) {
        let pal = self.palette;
        p.scoped(|p| {
            p.translate(self.orbit);
            self.draw_tunnel(p, &pal);
            self.draw_arcs(p, &pal);
            self.draw_scale(p, &pal);
            self.draw_rev_lights(p, &pal);
            self.draw_gear_zone(p, &pal);
            self.draw_speed(p, &pal);
            self.draw_band(p, &pal);
            self.draw_glass(p);
            logo_zone(p, LOGO, &self.logo, self.faces.logo, LogoVariant::Full, &pal);
            p.layer(LayerOptions::bloom(), |p| self.draw_bloom(p, &pal));
        });
    }

    /// The screen: the Blender tunnel (its electric blue rendered in) clipped to the rounded
    /// screen, the floor scan lines and the lit bottom strip.
    fn draw_tunnel(&self, p: &mut Painter<'_>, _pal: &Palette) {
        let blue = Color::srgb8(BLUE[0], BLUE[1], BLUE[2], 255);
        p.scoped(|p| {
            p.clip(TUNNEL, SCREEN_R);
            p.set_blend(BlendMode::Add);
            if let Some(tunnel) = self.art.tunnel {
                p.fill(
                    &Shape::rect(TUNNEL),
                    ImagePaint::new(tunnel, TUNNEL).tint(Color::WHITE.with_alpha(TUNNEL_GAIN)),
                );
            } else {
                // Fallback: a blue room glow, floor strips in perspective.
                let vp = vec2(0.0, HORIZON_Y);
                p.fill(
                    &Shape::rect(TUNNEL),
                    Gradient::radial(vp, 760.0)
                        .stop(0.0, blue.fade(0.6))
                        .stop(1.0, blue.fade(0.12)),
                );
                for x in [-3.6f32, -2.4, -1.2, 1.2, 2.4, 3.6] {
                    let near = vec2(x * FOCAL_PX / SCAN_Z[0], HORIZON_Y + EYE_M * FOCAL_PX / SCAN_Z[0]);
                    p.fill(
                        &Shape::Line {
                            a: near,
                            b: vp,
                            width_a: 2.0,
                            width_b: 0.5,
                            cap: Cap::Butt,
                        },
                        blue.fade(0.6),
                    );
                }
            }
            // Floor scan lines scrolling towards the driver with the road speed.
            let mut z = SCAN_Z[0] + (SCAN_STEP_M - self.scan);
            while z < SCAN_Z[1] {
                let y = HORIZON_Y + EYE_M * FOCAL_PX / z;
                let hw = (HALF_W_M * FOCAL_PX / z).min(TUNNEL.max.x);
                let fade = (1.0 - (z - SCAN_Z[0]) / (SCAN_Z[1] - SCAN_Z[0])).clamp(0.0, 1.0);
                if y < BAND_STRIP_Y - 6.0 {
                    p.fill(&Shape::line(vec2(-hw, y), vec2(hw, y), 1.5), blue.fade(0.3 * fade));
                }
                z += SCAN_STEP_M;
            }
        });
        // The bottom strip the band sits on: a deep blue glass shelf (darkened under the text),
        // its lit edge on top.
        p.scoped(|p| {
            p.clip(TUNNEL, SCREEN_R);
            let strip = Rect::from_points(vec2(TUNNEL.min.x, BAND_STRIP_Y), TUNNEL.max);
            p.fill(
                &Shape::rect(strip),
                Gradient::linear(vec2(0.0, strip.min.y), vec2(0.0, strip.max.y))
                    .stop(0.0, Color::srgb8(4, 18, 52, 255).with_alpha(0.7))
                    .stop(1.0, Color::srgb8(2, 10, 30, 255).with_alpha(0.85)),
            );
            p.set_blend(BlendMode::Add);
            p.fill(
                &Shape::line(vec2(TUNNEL.min.x, strip.min.y), vec2(TUNNEL.max.x, strip.min.y), 3.0),
                blue.fade(0.7),
            );
        });
    }

    /// The Blender cover glass: the light-catching edge round the screen.
    fn draw_glass(&self, p: &mut Painter<'_>) {
        if let Some(glass) = self.art.glass {
            p.fill(&Shape::rect(ENVELOPE), ImagePaint::new(glass, ENVELOPE));
        }
    }

    /// The colour of the lit scale: 70% white, through amber to red over the last 15% before the
    /// shift rpm.
    fn scale_color(&self, pal: &Palette) -> Color {
        let shift = self.sig.shift_rpm.max(1.0);
        let k = ((self.sig.rpm - shift * (1.0 - SCALE_HOT)) / (shift * SCALE_HOT)).clamp(0.0, 1.0);
        let k = if k.is_finite() { k } else { 0.0 };
        let white = pal.roles.ink.fade(0.7);
        if k < 0.5 {
            white.lerp(pal.roles.caution, k * 2.0)
        } else {
            pal.roles.caution.lerp(pal.roles.warning, (k - 0.5) * 2.0)
        }
    }

    /// The mirrored rev scale on the horizon: the line, ticks, numerals, the red segment and the
    /// fill up to the engine speed.
    fn draw_scale(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let max = self.sig.max_rpm.max(1000.0);
        let shift = if self.sig.shift_rpm > 0.0 {
            self.sig.shift_rpm.min(max - 800.0)
        } else {
            max - 800.0
        };
        let red = roles.warning;
        let strobe = self.strobe();
        let numeral = TextStyle::new(self.faces.numeral, NUMERAL_CAP)
            .paint(roles.ink.fade(0.7))
            .align(Align::Center, VAlign::Baseline)
            .tabular();
        let red_numeral = numeral.paint(red);
        let small = TextStyle::new(self.faces.label, SMALL_CAP)
            .paint(roles.ink_label)
            .align(Align::Center, VAlign::CapTop);
        let y = HORIZON_Y;
        let fill = self.rev.value().clamp(0.0, 1.0);
        let lit = self.scale_color(pal);
        for side in [-1.0f32, 1.0] {
            let x = |share: f32| side * Self::scale_x(share);
            p.fill(
                &Shape::line(vec2(x(0.0), y), vec2(x(1.0), y), 2.0),
                roles.ink.fade(0.45),
            );
            p.fill(
                &Shape::line(vec2(x(shift / max), y), vec2(x(1.0), y), 4.0),
                red.fade(0.5 + 0.5 * strobe),
            );
            if fill > 0.002 {
                // The lit span: a 5 px core over a soft 12 px glow.
                p.scoped(|p| {
                    p.set_blend(BlendMode::Add);
                    p.fill(
                        &Shape::line(vec2(x(0.0), y), vec2(x(fill), y), 12.0),
                        Gradient::linear(vec2(x(0.0), y), vec2(x(fill), y))
                            .stop(0.0, lit.fade(0.0))
                            .stop(1.0, lit.fade(0.3)),
                    );
                });
                p.fill(
                    &Shape::line(vec2(x(0.0), y), vec2(x(fill), y), 5.0),
                    Gradient::linear(vec2(x(0.0), y), vec2(x(fill), y))
                        .stop(0.0, roles.ink.fade(0.35))
                        .stop(1.0, lit),
                );
            }
            let mut r = 500.0;
            while r <= max + 1.0 {
                let tx = x(r / max);
                let major = (r / 1000.0).fract().abs() < 1e-3;
                let len = if major { 12.0 } else { 6.0 };
                let col = if r >= shift { red } else { roles.ink.fade(0.55) };
                p.fill(&Shape::line(vec2(tx, y), vec2(tx, y + len), 1.5), col);
                r += 500.0;
            }
            let mut k = 1u32;
            while (k as f32) * 1000.0 <= max + 1.0 {
                if k == 1 || k.is_multiple_of(2) {
                    let rpm = k as f32 * 1000.0;
                    let style = if rpm >= shift { &red_numeral } else { &numeral };
                    p.number(vec2(x(rpm / max), y - 12.0), i64::from(k), 2, style, None);
                }
                k += 1;
            }
            p.text(vec2(x(1.0) - side * 40.0, y + 18.0), "x1000/min", &small);
        }
    }

    /// The rev light on both sides: a volumetric wall of light standing on the scale at the engine
    /// speed, a fan of streaks leaning with the tunnel wall, and its bloom spilling onto the
    /// floor. Amber, red from the shift rpm.
    fn draw_rev_lights(&self, p: &mut Painter<'_>, pal: &Palette) {
        let share = self.rev.value().clamp(0.0, 1.0);
        let col = self.rev_color(pal);
        let k = self.strobe();
        if k <= 0.0 {
            return;
        }
        p.scoped(|p| {
            p.clip(TUNNEL, SCREEN_R);
            // A dark pool first, so the amber reads as amber on the bright blue room.
            for side in [-1.0f32, 1.0] {
                let c = vec2(side * Self::scale_x(share), HORIZON_Y - 30.0);
                p.fill(
                    &Shape::circle(c, 110.0),
                    Gradient::radial(c, 110.0)
                        .stop(0.0, pal.roles.oled_black.with_alpha(0.5 * k))
                        .stop(1.0, pal.roles.oled_black.with_alpha(0.0)),
                );
            }
            p.set_blend(BlendMode::Add);
            for side in [-1.0f32, 1.0] {
                let bx = side * Self::scale_x(share);
                let base = vec2(bx, HORIZON_Y);
                // The light pooled on the floor in front of the wall (a flattened ellipse).
                p.scoped(|p| {
                    p.translate(vec2(bx, HORIZON_Y + 26.0));
                    p.transform(&fh6_kit::math::Affine::scale_xy(1.0, 0.32));
                    p.fill(
                        &Shape::circle(Vec2::ZERO, 120.0),
                        Gradient::radial(Vec2::ZERO, 120.0)
                            .stop(0.0, col.fade(0.45 * k))
                            .stop(0.5, col.fade(0.14 * k))
                            .stop(1.0, col.fade(0.0)),
                    );
                });
                // The wall: a broad soft body leaning in towards the vanishing point...
                let top = base + vec2(-side * WALL_H * 0.22, -WALL_H * 0.62);
                p.fill(
                    &Shape::Line {
                        a: base,
                        b: top,
                        width_a: WALL_W,
                        width_b: WALL_W * 0.45,
                        cap: Cap::Butt,
                    },
                    Gradient::linear(base, top)
                        .stop(0.0, col.fade(0.6 * k))
                        .stop(0.5, col.fade(0.22 * k))
                        .stop(1.0, col.fade(0.0)),
                );
                // ...made of light streaks fanning up from the scale...
                const STREAKS: usize = 9;
                for i in 0..STREAKS {
                    let u = i as f32 / (STREAKS - 1) as f32 - 0.5;
                    let foot = base + vec2(u * WALL_W, 0.0);
                    let h = WALL_H * (0.75 - 0.35 * (u * 2.0).abs());
                    let tip = foot + vec2(-side * h * 0.3 + u * 18.0, -h);
                    p.fill(
                        &Shape::Line {
                            a: foot,
                            b: tip,
                            width_a: 3.0,
                            width_b: 1.0,
                            cap: Cap::Butt,
                        },
                        Gradient::linear(foot, tip)
                            .stop(0.0, col.fade(0.85 * k))
                            .stop(1.0, col.fade(0.0)),
                    );
                }
                // ...and its reflection in the glossy floor.
                let foot = base + vec2(side * WALL_H * 0.1, WALL_H * 0.32);
                p.fill(
                    &Shape::Line {
                        a: base,
                        b: foot,
                        width_a: WALL_W * 0.8,
                        width_b: WALL_W * 0.3,
                        cap: Cap::Butt,
                    },
                    Gradient::linear(base, foot)
                        .stop(0.0, col.fade(0.32 * k))
                        .stop(1.0, col.fade(0.0)),
                );
            }
        });
    }

    /// The Blender centre panel standing on the horizon, and the "Gear" label under it between two
    /// hairlines (the gear is a bloom core).
    fn draw_gear_zone(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let rect = PANEL.expand(PANEL_MARGIN);
        if let Some(panel) = self.art.panel {
            p.fill(&Shape::rect(rect), ImagePaint::new(panel, rect));
        } else {
            p.fill(&Shape::round_rect(PANEL, 22.0), roles.oled_black.with_alpha(0.92));
            p.stroke(
                &Shape::round_rect(PANEL, 22.0),
                roles.rim_specular.with_alpha(0.45),
                fh6_kit::Stroke::rim_px(1.0),
            );
        }
        let label = TextStyle::new(self.faces.label, SMALL_CAP)
            .paint(roles.ink.fade(0.85))
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapMiddle);
        let ly = PANEL_LABEL_Y + SMALL_CAP * 0.5;
        p.text(vec2(0.0, ly), "Gear", &label);
        for side in [-1.0f32, 1.0] {
            let a = vec2(side * 40.0, ly);
            let b = vec2(side * (40.0 + LABEL_RULE), ly);
            p.fill(&Shape::line(a, b, 1.0), roles.ink.fade(0.4));
        }
    }

    /// Speed at the top centre between two hairline rails, its unit underneath.
    fn draw_speed(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        // AMG's speed: bold, wide, slightly oblique.
        let mut style = TextStyle::new(self.faces.speed, SPEED_CAP)
            .paint(roles.ink)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        style.slant = SPEED_SLANT;
        let v = self.speed.value().clamp(0, 999);
        let cells = if v >= 100 {
            3
        } else if v >= 10 {
            2
        } else {
            1
        };
        p.number(SPEED_C, v, cells, &style, None);
        let base = SPEED_C.y + SPEED_CAP * 0.5;
        for side in [-1.0f32, 1.0] {
            p.fill(
                &Shape::line(vec2(side * RAIL_X[0], base), vec2(side * RAIL_X[1], base), 1.0),
                Gradient::linear(vec2(side * RAIL_X[0], base), vec2(side * RAIL_X[1], base))
                    .stop(0.0, roles.ink.fade(0.5))
                    .stop(1.0, roles.ink.fade(0.0)),
            );
        }
        let unit = TextStyle::new(self.faces.label, UNIT_CAP)
            .paint(roles.ink_label)
            .align(Align::Center, VAlign::CapTop);
        let label = match self.sig.unit {
            SpeedUnit::Mph => "mph",
            SpeedUnit::Kmh => "km/h",
        };
        p.text(vec2(0.0, UNIT_Y), label, &unit);
    }

    /// Torque (left) and power (right) arcs on lit wall panels.
    fn draw_arcs(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let metric = self.sig.unit == SpeedUnit::Kmh;
        let (tq_k, tq_unit) = if metric { (1.0, "N·m") } else { (0.737_562, "lb ft") };
        let (pw_k, pw_unit) = if metric {
            (1.0 / 1000.0, "kW")
        } else {
            (1.0 / 745.699_9, "HP")
        };
        let rows = [
            (-1.0f32, self.torque_nm() * tq_k, self.peak_torque_nm * tq_k, tq_unit),
            (1.0f32, self.power_w.value() * pw_k, self.peak_power_w * pw_k, pw_unit),
        ];
        let top_style = TextStyle::new(self.faces.numeral, 22.0)
            .paint(roles.ink_label)
            .align(Align::Center, VAlign::Baseline)
            .tabular();
        let value_style = TextStyle::new(self.faces.numeral, 24.0)
            .paint(roles.caution)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        let unit_style = TextStyle::new(self.faces.label, SMALL_CAP)
            .paint(roles.ink_label)
            .align(Align::Center, VAlign::CapTop);
        for (side, value, peak, unit) in rows {
            let top = Self::arc_top(peak);
            // The lit wall panel behind the gauge.
            let mid = arc_point(side, 0.5);
            let panel = Rect::from_points(vec2(mid.x - 25.0, ARC_Y[1] - 10.0), vec2(mid.x + 25.0, ARC_Y[0] + 10.0));
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                p.fill(
                    &Shape::round_rect(panel, 12.0),
                    Gradient::linear(vec2(panel.center().x, panel.min.y), vec2(panel.center().x, panel.max.y))
                        .stop(0.0, pal.primary.fade(0.0))
                        .stop(0.5, pal.primary.fade(0.07))
                        .stop(1.0, pal.primary.fade(0.0)),
                );
            });
            let mut pts = [Vec2::ZERO; ARC_POINTS];
            for (i, q) in pts.iter_mut().enumerate() {
                *q = arc_point(side, i as f32 / (ARC_POINTS - 1) as f32);
            }
            let mut i = 0;
            while i < ARC_POINTS - 1 {
                let end = (i + 8).min(ARC_POINTS - 1);
                p.fill(
                    &Shape::Polyline {
                        points: &pts[i..=end],
                        width: 2.0,
                        closed: false,
                    },
                    roles.ink.fade(0.35),
                );
                i = end;
            }
            for k in 0..=8 {
                let u = k as f32 / 8.0;
                let a = arc_point(side, u);
                p.fill(&Shape::line(a, a + vec2(side * -8.0, 0.0), 1.5), roles.ink.fade(0.45));
            }
            let share = if top > 0.0 { (value / top).clamp(0.0, 1.0) } else { 0.0 };
            let n = ((share * (ARC_POINTS - 1) as f32).round() as usize).min(ARC_POINTS - 1);
            let mut i = 0;
            while i < n {
                let end = (i + 8).min(n);
                p.fill(
                    &Shape::Polyline {
                        points: &pts[i..=end],
                        width: 4.0,
                        closed: false,
                    },
                    pal.primary,
                );
                i = end;
            }
            let mark = arc_point(side, share);
            p.fill(
                &Shape::line(mark + vec2(side * 10.0, 0.0), mark - vec2(side * 18.0, 0.0), 4.0),
                roles.caution,
            );
            let shown = value.round().clamp(0.0, 9999.0) as i64;
            let top_at = arc_point(side, 1.0) + vec2(side * 6.0, -14.0);
            p.number(top_at, top.round() as i64, 4, &top_style, None);
            // The live value in amber under the gauge, its unit beneath.
            let bottom = arc_point(side, 0.0) + vec2(side * 6.0, 26.0);
            p.number(bottom, shown, 4, &value_style, None);
            p.text(bottom + vec2(0.0, 18.0), unit, &unit_style);
        }
    }

    /// The bottom band: a light strip, boost on the left, throttle and brake on the right, in
    /// segmented bars with uppercase labels (the POWER / CHARGE pair's place).
    fn draw_band(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        // The band's light strip.
        let sy = BAND_STRIP_Y;
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            for (a, b) in [
                (vec2(0.0, sy), vec2(-BAND_STRIP_HALF, sy)),
                (vec2(0.0, sy), vec2(BAND_STRIP_HALF, sy)),
            ] {
                p.fill(
                    &Shape::line(a, b, 3.0),
                    Gradient::linear(a, b)
                        .stop(0.0, pal.primary.fade(0.6))
                        .stop(0.7, pal.primary.fade(0.45))
                        .stop(1.0, pal.primary.fade(0.0)),
                );
            }
        });
        let label = TextStyle::new(self.faces.label, BAND_LABEL_CAP)
            .paint(roles.ink_label)
            .tracking(self.tracking)
            .align(Align::Left, VAlign::Baseline);
        let value = TextStyle::new(self.faces.numeral, 22.0)
            .paint(roles.ink_muted)
            .align(Align::Right, VAlign::Baseline)
            .tabular();
        let metric = self.sig.unit == SpeedUnit::Kmh;
        let boost = self.boost_psi.value();
        let (scaled, decimals, unit) = if metric {
            ((boost / 14.503_774 * 100.0).round() as i64, 2u8, "BOOST  BAR")
        } else {
            ((boost * 10.0).round() as i64, 1u8, "BOOST  PSI")
        };
        let bar = |p: &mut Painter<'_>, x: [f32; 2], share: f32, col: Color| {
            let w = x[1] - x[0];
            let seg = (w + SEG_GAP) / SEGMENTS as f32 - SEG_GAP;
            let lit = share.clamp(0.0, 1.0) * SEGMENTS as f32;
            for i in 0..SEGMENTS {
                let x0 = x[0] + i as f32 * (seg + SEG_GAP);
                let r = Rect::from_points(vec2(x0, BAND_Y - 2.0), vec2(x0 + seg, BAND_Y + 2.0));
                let on = (lit - i as f32).clamp(0.0, 1.0);
                p.fill(&Shape::rect(r), roles.ink.fade(0.14));
                if on > 0.01 {
                    p.fill(&Shape::rect(r), col.fade(on));
                }
            }
        };
        p.text(vec2(BOOST_X[0], BAND_Y - 12.0), unit, &label);
        draw_fixed(
            p,
            vec2(BOOST_X[1], BAND_Y - 12.0),
            scaled.clamp(-999, 9999),
            decimals,
            &value,
        );
        bar(p, BOOST_X, boost.max(0.0) / BOOST_FULL_PSI, pal.primary);
        let pedals = [
            ("THROTTLE", self.throttle.value(), pal.primary),
            ("BRAKE", self.brake.value(), roles.warning),
        ];
        for (i, (name, v, col)) in pedals.iter().enumerate() {
            let x = PEDAL_X[i];
            p.text(vec2(x[0], BAND_Y - 12.0), name, &label);
            bar(p, x, *v, *col);
        }
    }

    /// The emissive cores: the gear, the rev-light cores and the Shiftlight chevrons.
    fn draw_bloom(&self, p: &mut Painter<'_>, pal: &Palette) {
        self.gear.draw(p, PANEL.center(), self.faces.gear, GEAR_CAP, pal);
        let k = self.strobe();
        let col = self.rev_color(pal);
        if k > 0.0 {
            let share = self.rev.value().clamp(0.0, 1.0);
            for side in [-1.0f32, 1.0] {
                let base = vec2(side * Self::scale_x(share), HORIZON_Y);
                let top = base + vec2(-side * WALL_H * 0.12, -WALL_H * 0.32);
                p.fill(
                    &Shape::Line {
                        a: base,
                        b: top,
                        width_a: 5.0,
                        width_b: 1.0,
                        cap: Cap::Butt,
                    },
                    col.lerp(pal.roles.ink.with_alpha(col.a), 0.3).fade(k),
                );
            }
        }
        // Shiftlight: an upshift chevron pair from the shift rpm (flashing on the limiter).
        let cue = self.shift_cue.value().clamp(0.0, 1.0) * k;
        if cue > 0.01 {
            let red = pal.roles.warning;
            for i in 0..2 {
                let c = CHEVRON_C + vec2(0.0, -(i as f32) * CHEVRON_PITCH);
                let pts = [
                    c + vec2(-CHEVRON_W, 10.0),
                    c + vec2(0.0, -10.0),
                    c + vec2(CHEVRON_W, 10.0),
                ];
                p.fill(
                    &Shape::Polyline {
                        points: &pts,
                        width: 4.0,
                        closed: false,
                    },
                    red.fade(cue * if i == 0 { 1.0 } else { 0.65 }),
                );
            }
        }
    }
}

/// A point on a side arc: `u` 0 at the bottom, 1 at the top; `side` −1 left, +1 right.
fn arc_point(side: f32, u: f32) -> Vec2 {
    let u = u.clamp(0.0, 1.0);
    let y = ARC_Y[0] + (ARC_Y[1] - ARC_Y[0]) * u;
    // A gentle bulge outwards at mid height, like the tunnel wall's curve.
    let bulge = ARC_BULGE * (u * core::f32::consts::PI).sin();
    vec2(side * (ARC_X + bulge), y)
}

/// `x` when finite, else 0.
fn finite(x: f32) -> f32 {
    if x.is_finite() {
        x
    } else {
        0.0
    }
}

/// Loads `assets/clusters/amg_mbux_superscreen/<name>` when present.
fn load_asset(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join("amg_mbux_superscreen").join(name);
    if !path.is_file() {
        return None;
    }
    setup.images.load_file(setup.device, setup.queue, &path, None).ok()
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(AmgMbuxSuperscreen::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENVELOPE: Rect = Rect {
        min: vec2(-720.0, -320.0),
        max: vec2(720.0, 240.0),
    };

    fn inside(r: Rect) -> bool {
        r.min.x >= ENVELOPE.min.x && r.max.x <= ENVELOPE.max.x && r.min.y >= ENVELOPE.min.y && r.max.y <= ENVELOPE.max.y
    }

    #[test]
    fn layout_fits_the_cockpit_envelope() {
        assert!(inside(TUNNEL) && inside(PANEL) && inside(LOGO));
        const { assert!(SPEED_C.y - SPEED_CAP * 0.5 >= ENVELOPE.min.y) };
        for side in [-1.0, 1.0] {
            for u in [0.0, 0.5, 1.0] {
                let q = arc_point(side, u);
                assert!(q.x.abs() <= ENVELOPE.max.x - 4.0 && q.y >= ENVELOPE.min.y, "{q:?}");
            }
        }
        // The horizon runs through the panel; the scale starts clear of it.
        const { assert!(PANEL.min.y < HORIZON_Y && PANEL.max.y > HORIZON_Y) };
        const { assert!(SCALE_X[0] > PANEL.max.x + 10.0 && SCALE_X[1] < ARC_X - 20.0) };
        // Speed sits above the chevrons, the chevrons above the panel.
        const { assert!(UNIT_Y + UNIT_CAP < CHEVRON_C.y - CHEVRON_PITCH - 10.0) };
        const { assert!(CHEVRON_C.y + 8.0 < PANEL.min.y) };
        const { assert!(LOGO.max.x - LOGO.min.x <= 220.0 && LOGO.max.y - LOGO.min.y <= 44.0) };
    }

    #[test]
    fn rev_scale_maps_zero_to_the_limiter() {
        assert!((AmgMbuxSuperscreen::scale_x(0.0) - SCALE_X[0]).abs() < 1e-3);
        assert!((AmgMbuxSuperscreen::scale_x(1.0) - SCALE_X[1]).abs() < 1e-3);
        assert!(AmgMbuxSuperscreen::rev_share(4350.0, 8700.0) - 0.5 < 1e-6);
        assert_eq!(AmgMbuxSuperscreen::rev_share(f32::NAN, 8700.0), 0.0);
        assert_eq!(AmgMbuxSuperscreen::rev_share(9999.0, 8700.0), 1.0);
    }

    #[test]
    fn limiter_and_arc_scales() {
        let sig = Signals {
            rpm: 8680.0,
            max_rpm: 8700.0,
            ..Signals::default()
        };
        assert!(AmgMbuxSuperscreen::on_limiter(&sig));
        assert!(!AmgMbuxSuperscreen::on_limiter(&Signals { rpm: 7000.0, ..sig }));
        assert_eq!(AmgMbuxSuperscreen::arc_top(0.0), ARC_MIN_TOP);
        assert_eq!(AmgMbuxSuperscreen::arc_top(412.0), 450.0);
        assert_eq!(AmgMbuxSuperscreen::arc_top(f32::NAN), ARC_MIN_TOP);
    }
}
