//! Kinetic Liquid Metal (`ClusterTheme::KineticLiquidMetal`), catalog row 27: the Fluid /
//! Generative family's pattern-setter (cockpit, build #7).
//!
//! A physical instrument, not a drawing. A machined brushed-titanium housing (rendered in Blender,
//! its grain a ComfyUI plate) holds a sealed 240° borosilicate channel round a domed glass ampoule.
//! The mercury inside is the tach: the Blender-rendered column is revealed along the channel up to
//! the live rpm, its round meniscus the exact reading. Under the gear the ampoule holds a mercury
//! pool: its body is the Blender-rendered mercury lens at full strength, its surface the ComfyUI
//! liquid-chrome plate, and a live GPU fluid (`fh6_kit::fluid`) swirls inside it whenever
//! something disturbs it. Glass rims and the dome's crown sheen (the Blender glass layer) add
//! over everything; only live data is vector.
//! - Rank 1: eleven mercury beads in the housing's rail light up outside-in (`ShiftLights`); only
//!   they strobe at the limiter. The gear (Saira Semi Condensed 800: Exo 2 ships variable-only and
//!   its overlapping contours notch in the kit's MSDF, see HANDOVER) floats on the pool.
//! - Rank 2: the tabular speed (Saira Semi Condensed 600) in the gap under the ampoule.
//! - Rank 3: the mercury column, etched rpm ticks inside it and numerals outside.
//! - Rank 4: THR / BRK test tubes (`go` / `warning` liquid) on the left wing; the G spirit-level
//!   vial (a mercury slug: position = felt lateral force, length = longitudinal), the G readout
//!   and the slip readout (`caution` above 8°) on the right.
//!
//! Signature moments:
//! - **Limiter:** the meniscus warms to `shift` (never flashes), droplets pinch off the column tip
//!   at 5 Hz, run down the capillary and drop into the pool (a GPU fluid splat each), and the pool
//!   rises the longer you hold it (16 px over 2 s), draining over 300 ms after the shift.
//! - **Upshift:** the old glyph sinks into the pool (0.92, gone in 50 ms), the new one surfaces
//!   from 1.12 with the 24 px slide (`HeroGear`), and the surface closes over it with one
//!   under-damped bob and a fluid impulse.
//! - **Drift / braking:** the pool tilts on `fluidSlosh` (≤ 22°), the vial slug slides and grows.
//!
//! Brief: `spec.md`; decisions and measurements: `HANDOVER.md`.
//!
//! # Zone table (local 4K px around the cockpit anchor (1920, 1835); instrument centre C (0, −40))
//!
//! | Zone | Element | Geometry |
//! |---|---|---|
//! | Z1 | bead rail · 11 beads | y −298 (+ 14 px sag at the ends), pitch 72, Ø26 |
//! | Z1 | gear · pool | Saira Semi Condensed 800 cap 168 centred (0, −84), floating on the pool surface at y 0 (rises to −16) |
//! | Z2 | speed | Saira Semi Condensed 600 cap 104 centred (0, 172), unit after it |
//! | Z3 | channel · column | centre line R 214 round C, tube r 22, column r 17.9, 240° from 150° (rpm 0) clockwise |
//! | Z3 | ticks · numerals | etched r 176–188 every 500 rpm · Titillium Web 600 cap 17 at r 165 (inside the channel) |
//! | Z3 | capillary | channel inner wall at the shift point (22.8°) → ampoule rim (40°) |
//! | Z4 | THR / BRK tubes | x −620 / −530, y −40..140, labels under |
//! | Z4 | G vial · G · slip | x 450..630 at y −10 · readouts at (540, 40) and (540, 130), labels under |
//! | Z5 | logo | crest zone at (−360, 196), 96 × 44 |
//! | — | housing / glass | 1440 × 600 centred on C (Blender layers, 2 px per local px) |
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::liquid::{LiquidChannel, LiquidMetal, LiquidSurface};
use crate::common::shift::LimiterCue;
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use core::f32::consts::{PI, TAU};
use fh6_kit::cluster::Setup;
use fh6_kit::fluid::{Fluid, FluidConfig};
use fh6_kit::{
    deg, vec2, wgpu, Align, BlendMode, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gradient, ImageId,
    ImagePaint, ImageWrap, LayerOptions, Layout, Logo, Painter, Palette, Rect, Shape, Signals, Spring, Stroke,
    TextStyle, Tokens, VAlign, Vec2, View,
};

/// The instrument centre (channel, ampoule).
const C: Vec2 = vec2(0.0, -40.0);
/// Channel centre-line radius and tube radius.
const CHANNEL_R: f32 = 214.0;
const TUBE_R: f32 = 22.0;
/// The rendered mercury column's radius (the tube bore less the wall).
const COLUMN_R: f32 = 17.9;
/// rpm 0 and the sweep (clockwise).
const START_DEG: f32 = 150.0;
const SWEEP_DEG: f32 = 240.0;
/// The ampoule's inner radius (the pool is clipped to it).
const AMPOULE_R: f32 = 138.0;
/// The pool's rest level (local y) and how far it rises on a held limiter.
const POOL_REST_Y: f32 = 0.0;
const POOL_RISE_PX: f32 = 16.0;
const POOL_RISE_S: f32 = 2.0;
const POOL_DRAIN_S: f32 = 0.3;
/// Half-height of the pool's visible top surface (the 2.5D ellipse) at the centre.
const SURFACE_H: f32 = 26.0;
/// Points along the pool surface.
const SURF_PTS: usize = 25;
/// Gear.
const GEAR_C: Vec2 = vec2(0.0, -84.0);
const GEAR_CAP: f32 = 168.0;
/// The old glyph's sink: scale 0.92, a dimmed start, out in 50 ms, and how far it travels.
const SINK_S: f32 = 0.05;
const SINK_SCALE: f32 = 0.92;
const SINK_ALPHA: f32 = 0.45;
const SINK_PX: f32 = 46.0;
/// The dark pad behind the gear, and how strongly the glass layer is drawn.
const GEAR_PAD: f32 = 0.72;
const GLASS_LEVEL: f32 = 0.4;
/// Speed.
const SPEED_C: Vec2 = vec2(0.0, 172.0);
const SPEED_CAP: f32 = 104.0;
/// Beads.
const BEADS: usize = 11;
const BEAD_PITCH: f32 = 72.0;
const BEAD_Y: f32 = -298.0;
const BEAD_SAG: f32 = 14.0;
const BEAD_R: f32 = 13.0;
/// Strobe: 10 Hz, off-phase floor, the first 100 ms held steady.
const STROBE_FLOOR: f32 = 0.25;
const STROBE_HOLD_S: f32 = 0.1;
const LOCK_RAMP_S: f32 = 0.06;
/// Scale.
const TICK_R: [f32; 3] = [176.0, 181.0, 188.0];
const NUMERAL_R: f32 = 165.0;
const NUMERAL_CAP: f32 = 17.0;
const MAX_TICKS: usize = 48;
/// Capillary: from the channel's inner wall at the shift point to the ampoule rim.
const CAP_TO_DEG: f32 = 40.0;
const CAP_SAG_PX: f32 = 12.0;
/// Capillary droplets: 5 Hz on the limiter, 0.4 s down the capillary.
const DROP_EVERY_S: f32 = 0.2;
const DROP_RUN_S: f32 = 0.4;
const MAX_DROPS: usize = 4;
/// Test tubes (THR, BRK).
const TUBE_X: [f32; 2] = [-620.0, -530.0];
const TUBE_Y: [f32; 2] = [-40.0, 140.0];
const TUBE_BORE: f32 = 11.0;
/// G vial.
const VIAL_X: [f32; 2] = [450.0, 630.0];
const VIAL_Y: f32 = -10.0;
const VIAL_BORE: f32 = 11.0;
const G_READ: Vec2 = vec2(540.0, 40.0);
const SLIP_READ: Vec2 = vec2(540.0, 130.0);
const SLIP_CAUTION_DEG: f32 = 8.0;
/// Logo crest zone.
const LOGO_C: Vec2 = vec2(-300.0, 186.0);
/// Blender layers: the housing and glass frame, and the core frame of the mercury column.
const FRAME: Rect = Rect {
    min: vec2(-720.0, -340.0),
    max: vec2(720.0, 260.0),
};
const CORE: Rect = Rect {
    min: vec2(-260.0, -300.0),
    max: vec2(260.0, 120.0),
};
/// The fluid grid over the pool.
const FLUID_RECT: Rect = Rect {
    min: vec2(-140.0, -40.0),
    max: vec2(140.0, 100.0),
};
const FLUID_GRID: (u32, u32) = (128, 64);
/// Seconds without a splat after which the fluid stops stepping (the dye has faded by then).
const FLUID_QUIET_S: f32 = 3.0;
/// Convection starts at this rpm fraction.
const CONVECT_FROM: f32 = 0.2;
/// The pool's under-damped bob (the tokens' fluidSlosh: T 0.62 s, ζ 0.35).
const BOB_T: f32 = 0.62;
const BOB_ZETA: f32 = 0.35;
const BOB_KICK: f32 = 260.0;
/// Hood fallback: scale the cockpit layout into the hood envelope.
const HOOD_SCALE: f32 = 0.7;
const HOOD_SHIFT: Vec2 = vec2(0.0, 8.0);

/// The faces this cluster sets (a user display font replaces gear and speed).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    metric: FontId,
    label: FontId,
    wide: FontId,
    role_display: FontId,
}

/// The bespoke Blender and ComfyUI assets (`assets/clusters/kinetic_liquid_metal/`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Assets {
    housing: Option<ImageId>,
    /// The column and the pool lens (one Blender layer).
    mercury: Option<ImageId>,
    glass: Option<ImageId>,
    chrome: Option<ImageId>,
}

/// The live GPU fluid in the pool (its own handles on the device: the cluster trait has no
/// per-frame GPU hook, see HANDOVER).
struct LiveFluid {
    device: wgpu::Device,
    queue: wgpu::Queue,
    fluid: Fluid,
    dye: ImageId,
    quiet: f32,
}

impl core::fmt::Debug for LiveFluid {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("LiveFluid").field("quiet", &self.quiet).finish()
    }
}

/// A damped oscillator for the pool surface's bob (px).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Bob {
    x: f32,
    v: f32,
}

impl Bob {
    fn kick(&mut self, v: f32) {
        self.v += v;
    }

    fn update(&mut self, dt: f32) {
        let w = TAU / BOB_T;
        let steps = (dt / (1.0 / 240.0)).ceil().clamp(1.0, 16.0) as usize;
        let h = dt / steps as f32;
        for _ in 0..steps {
            let a = -w * w * self.x - 2.0 * BOB_ZETA * w * self.v;
            self.v += a * h;
            self.x += self.v * h;
        }
        if self.x.abs() < 0.01 && self.v.abs() < 0.05 {
            *self = Self::default();
        }
    }

    fn moving(&self) -> bool {
        self.x != 0.0 || self.v != 0.0
    }
}

/// One rpm tick: its fraction of max rpm and its numeral (0 for a 500 rpm minor tick).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Tick {
    frac: f32,
    label: u8,
}

/// The Kinetic Liquid Metal cluster.
#[derive(Debug)]
pub struct KineticLiquidMetal {
    faces: Faces,
    assets: Assets,
    fluid: Option<LiveFluid>,
    sig: Signals,
    palette: Palette,
    view: View,
    logo: Logo,
    light: VirtualLight,
    channel: LiquidChannel,
    surface: LiquidSurface,
    shift: ShiftLights,
    lock: LimiterCue,
    gear: HeroGear,
    speed: TabularSpeed,
    /// The glyph that sinks on a change, and seconds since it started (negative: none).
    sinking: fh6_kit::Gear,
    sink_t: f32,
    bob: Bob,
    /// Pool rise (px, 0..POOL_RISE_PX).
    rise: f32,
    /// Capillary droplets: progress 0..1 (negative: free slot).
    drops: [f32; MAX_DROPS],
    drop_due: f32,
    /// The chrome plate's scroll (px).
    chrome_phase: f32,
    throttle: Spring,
    brake: Spring,
    slug_x: Spring,
    slug_len: Spring,
    ticks: [Tick; MAX_TICKS],
    n_ticks: usize,
    tick_key: f32,
    reduced_flash: bool,
    micro_cap: f32,
    tracking: f32,
}

impl KineticLiquidMetal {
    /// Builds the cluster: faces, the optional bespoke assets and the live fluid.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "fluidGenerative");
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Saira Semi Condensed", 800, false).unwrap_or(display),
            speed: setup.fonts.find("Saira Semi Condensed", 600, false).unwrap_or(display),
            metric: setup.fonts.find("Saira Semi Condensed", 600, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        let assets = Assets {
            housing: load_asset(setup, "housing.png"),
            mercury: load_asset(setup, "mercury.png"),
            glass: load_asset(setup, "glass_body.png"),
            chrome: load_asset(setup, "column_reflection.png"),
        };
        let fluid = {
            let config = FluidConfig {
                pressure_iterations: 16,
                velocity_dissipation: 0.8,
                dye_dissipation: 0.9,
                vorticity: 28.0,
                pressure_decay: 0.8,
            };
            let fluid = Fluid::new(setup.device, FLUID_GRID.0, FLUID_GRID.1, config);
            let dye = setup.images.register_view(setup.device, fluid.dye_view(), fluid.size());
            Some(LiveFluid {
                device: setup.device.clone(),
                queue: setup.queue.clone(),
                fluid,
                dye,
                quiet: FLUID_QUIET_S,
            })
        };
        Self {
            faces,
            assets,
            fluid,
            sig: Signals::default(),
            palette,
            view: View::Cockpit,
            logo: Logo::default(),
            light: VirtualLight::new(t),
            channel: LiquidChannel::new(t).with_sweep(deg(START_DEG), deg(SWEEP_DEG)),
            surface: LiquidSurface::new(t),
            shift: ShiftLights::new(BEADS as u32),
            lock: LimiterCue::new(),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            sinking: fh6_kit::Gear::Neutral,
            sink_t: -1.0,
            bob: Bob::default(),
            rise: 0.0,
            drops: [-1.0; MAX_DROPS],
            drop_due: 0.0,
            chrome_phase: 0.0,
            throttle: Spring::new(t.springs.snap, 0.0),
            brake: Spring::new(t.springs.snap, 0.0),
            slug_x: Spring::new(t.springs.fluid_slosh, 0.0),
            slug_len: Spring::new(t.springs.fluid_slosh, 0.0),
            ticks: [Tick::default(); MAX_TICKS],
            n_ticks: 0,
            tick_key: -1.0,
            reduced_flash: false,
            micro_cap: t.type_scale.micro_label.max(18.0),
            tracking: t.type_scale.label_tracking,
        }
    }

    /// Lays the scale out again when the car's max rpm changes (no allocation).
    fn layout_ticks(&mut self, max_rpm: f32) {
        if max_rpm == self.tick_key {
            return;
        }
        self.tick_key = max_rpm;
        self.n_ticks = 0;
        if !(max_rpm.is_finite() && max_rpm > 1000.0) {
            return;
        }
        let mut k = 0u32;
        while self.n_ticks < MAX_TICKS {
            let rpm = k as f32 * 500.0;
            if rpm > max_rpm + 1.0 {
                break;
            }
            let label = if k.is_multiple_of(2) { (k / 2) as u8 } else { 0 };
            self.ticks[self.n_ticks] = Tick {
                frac: rpm / max_rpm,
                label,
            };
            self.n_ticks += 1;
            k += 1;
        }
    }

    /// The pool level (local y) this frame.
    fn level(&self) -> f32 {
        POOL_REST_Y - self.rise
    }

    /// The pool surface's height at `x` (local y): level, tilt and the bob.
    fn surface_y(&self, x: f32) -> f32 {
        let slope = self.surface.tilt().tan().clamp(-1.0, 1.0);
        let u = (x / AMPOULE_R).clamp(-1.0, 1.0);
        self.level() + slope * x + self.bob.x * (PI * u * 0.5).cos()
    }

    /// The pool's chord half-width at the surface (where it meets the ampoule wall).
    fn chord(&self) -> f32 {
        let d = self.level() - C.y;
        (AMPOULE_R * AMPOULE_R - d * d).max(0.0).sqrt()
    }

    /// The capillary's point at `u` (0 = channel inner wall at the shift point, 1 = ampoule rim).
    fn capillary_at(&self, u: f32) -> Vec2 {
        let a = Vec2::polar(C, CHANNEL_R - TUBE_R + 6.0, self.shift_angle());
        let b = Vec2::polar(C, AMPOULE_R - 3.0, deg(CAP_TO_DEG));
        let m = (a + b) * 0.5 + vec2(0.0, CAP_SAG_PX);
        let v = 1.0 - u;
        a * (v * v) + m * (2.0 * v * u) + b * (u * u)
    }

    /// The screen angle of the car's shift point on the channel.
    fn shift_angle(&self) -> f32 {
        let f = if self.sig.max_rpm > 1.0 {
            (self.sig.shift_rpm / self.sig.max_rpm).clamp(0.0, 1.0)
        } else {
            0.97
        };
        self.channel.angle_at(f)
    }

    /// The colour of bead `i` this frame (strobing only at the limiter).
    fn bead_color(&self, i: usize, pal: &Palette) -> Option<Color> {
        if !self.shift.over_shift() || self.reduced_flash {
            return self.shift.color_of(i, pal);
        }
        let t = self.lock.held() - STROBE_HOLD_S;
        let on = t < 0.0 || (t * 10.0).fract() < 0.5;
        Some(if on { pal.shift } else { pal.shift.fade(STROBE_FLOOR) })
    }

    /// Fluid UV of a local point.
    fn fluid_uv(pt: Vec2) -> Vec2 {
        vec2(
            (pt.x - FLUID_RECT.min.x) / FLUID_RECT.width(),
            (pt.y - FLUID_RECT.min.y) / FLUID_RECT.height(),
        )
    }

    fn splat(&mut self, at: Vec2, force: Vec2, color: Color, radius: f32) {
        if let Some(f) = self.fluid.as_mut() {
            if f.fluid.splat(Self::fluid_uv(at), force, color, radius) {
                f.quiet = 0.0;
            }
        }
    }
}

/// Bead centre `i` (0 = leftmost).
fn bead_center(i: usize) -> Vec2 {
    let half = (BEADS - 1) as f32 * 0.5 * BEAD_PITCH;
    let x = (i as f32 - (BEADS - 1) as f32 * 0.5) * BEAD_PITCH;
    vec2(x, BEAD_Y + BEAD_SAG * (x / half) * (x / half))
}

/// A tiny 0..1 hash for deterministic jitter.
fn hash01(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

impl Cluster for KineticLiquidMetal {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = input.dt.clamp(0.0, 0.25);
        let sig = *input.signals;
        self.sig = sig;
        self.palette = *input.palette;
        self.view = input.view;
        self.reduced_flash = input.reduced_flash;
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
        if input.fonts.display != self.faces.role_display {
            self.faces.gear = input.fonts.display;
            self.faces.speed = input.fonts.display;
            self.faces.metric = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }
        self.layout_ticks(sig.max_rpm);
        self.light.update(sig.g_lat, dt);
        self.channel.update(&sig, dt);
        let tilt_before = self.surface.tilt();
        self.surface.update(&sig, dt);
        let tilt_rate = if dt > 0.0 {
            (self.surface.tilt() - tilt_before) / dt
        } else {
            0.0
        };
        self.shift.update(&sig, &self.palette, input.t, dt, input.reduced_flash);
        self.lock.update(self.shift.over_shift(), LOCK_RAMP_S, dt);
        let before = self.gear.gear();
        self.gear.update(sig.gear, self.lock.held(), dt);
        self.speed.update(sig.speed);
        self.throttle.update(sig.throttle.clamp(0.0, 1.0), dt);
        self.brake.update(sig.brake.clamp(0.0, 1.0), dt);
        self.slug_x.update((-sig.g_lat / 1.5).clamp(-1.0, 1.0), dt);
        self.slug_len.update((sig.g_long.abs() / 1.2).clamp(0.0, 1.0), dt);

        let pal = self.palette;
        // Upshift / downshift: the old glyph sinks, the surface bobs, the fluid takes an impulse.
        if self.gear.since_change() == 0.0 {
            self.sinking = before;
            self.sink_t = 0.0;
            let up = self.gear.was_upshift();
            self.bob.kick(if up { BOB_KICK } else { -0.6 * BOB_KICK });
            let at = vec2(0.0, self.level() + 6.0);
            self.splat(at, vec2(0.0, 0.9), pal.primary.lerp(pal.roles.ink, 0.5).fade(0.1), 0.16);
            self.splat(at - vec2(60.0, 0.0), vec2(-0.7, 0.2), pal.primary.fade(0.08), 0.1);
            self.splat(at + vec2(60.0, 0.0), vec2(0.7, 0.2), pal.primary.fade(0.08), 0.1);
        } else if self.sink_t >= 0.0 {
            self.sink_t += dt;
            if self.sink_t > SINK_S {
                self.sink_t = -1.0;
            }
        }
        self.bob.update(dt);

        // The pool rises while the limiter is held and drains after.
        let held = self.channel.limiter() > 0.5;
        self.rise = if held {
            (self.rise + dt * POOL_RISE_PX / POOL_RISE_S).min(POOL_RISE_PX)
        } else {
            (self.rise - dt * POOL_RISE_PX / POOL_DRAIN_S).max(0.0)
        };

        // Capillary droplets at 5 Hz on the limiter; each lands in the pool as a splat.
        if held {
            self.drop_due -= dt;
            if self.drop_due <= 0.0 {
                self.drop_due += DROP_EVERY_S;
                if let Some(slot) = self.drops.iter_mut().find(|d| **d < 0.0) {
                    *slot = 0.0;
                }
            }
        } else {
            self.drop_due = 0.0;
        }
        let mut landed = 0u32;
        for d in &mut self.drops {
            if *d >= 0.0 {
                *d += dt / DROP_RUN_S;
                if *d >= 1.0 {
                    *d = -1.0;
                    landed += 1;
                }
            }
        }
        for k in 0..landed {
            let at = self.capillary_at(1.0);
            let warm = pal.primary.lerp(pal.shift, 0.6);
            let jitter = hash01((input.t * 997.0) as u32 + k);
            self.splat(at, vec2(-0.5 - 0.4 * jitter, 0.4), warm.fade(0.2), 0.06);
        }
        // Slosh stirs the pool where the surface moves most.
        if tilt_rate.abs() > 0.05 {
            let s = tilt_rate.clamp(-3.0, 3.0);
            let level = self.level();
            let col = pal.primary.fade((0.05 * s.abs()).min(0.15));
            self.splat(vec2(-80.0, level + 10.0), vec2(0.0, 0.35 * s), col, 0.12);
            self.splat(vec2(80.0, level + 10.0), vec2(0.0, -0.35 * s), col, 0.12);
        }
        // Convection: above a fifth of the rev range heat rises through the pool from the
        // bottom of the bowl, faster and brighter with the revs (none at idle, so idle is still).
        let heat = ((sig.rpm_fraction - CONVECT_FROM) / (1.0 - CONVECT_FROM)).clamp(0.0, 1.0);
        if heat > 0.0 {
            let seed = (input.t * 60.0) as u32;
            let x = (hash01(seed) - 0.5) * 180.0;
            let at = vec2(x, C.y + AMPOULE_R - 18.0);
            let col = pal
                .primary
                .lerp(pal.shift, self.channel.limiter() * 0.7)
                .fade(0.035 + 0.06 * heat);
            let drift = (hash01(seed ^ 0x9E37) - 0.5) * 0.6;
            self.splat(at, vec2(drift, -0.5 - 0.9 * heat), col, 0.07);
        }

        // The chrome plate moves only while the liquid does.
        let motion = (tilt_rate.abs() * 1.5 + self.bob.v.abs() / 120.0 + self.channel.limiter()).min(1.0);
        self.chrome_phase = (self.chrome_phase + dt * (40.0 * motion + 400.0 * tilt_rate)).rem_euclid(1024.0);

        if let Some(f) = self.fluid.as_mut() {
            if f.quiet < FLUID_QUIET_S {
                f.fluid.step_submit(&f.device, &f.queue, dt);
                f.quiet += dt;
            }
        }
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        let pal = self.palette;
        p.scoped(|p| {
            if layout.view == View::Hood {
                p.translate(HOOD_SHIFT);
                p.scale(HOOD_SCALE);
            }
            self.draw_housing(p, &pal);
            self.draw_scale(p, &pal);
            self.draw_column(p, &pal);
            self.draw_capillary(p, &pal);
            self.draw_pool(p, &pal);
            self.draw_tubes(p, &pal);
            self.draw_vial(p, &pal);
            if let Some(glass) = self.assets.glass {
                // Light on black stored as straight alpha: the glass rims and the crown sheen,
                // held back so the empty tube never out-shines the mercury in it.
                p.fill(
                    &Shape::rect(FRAME),
                    ImagePaint::new(glass, FRAME).tint(pal.roles.ink.with_alpha(1.0).fade(GLASS_LEVEL)),
                );
            }
            self.draw_gear(p, &pal);
            self.draw_beads(p, &pal);
            self.draw_readouts(p, &pal);
        });
    }

    fn animating(&self) -> bool {
        self.channel.animating()
            || self.surface.animating()
            || self.shift.animating()
            || self.lock.animating()
            || self.gear.animating()
            || self.sink_t >= 0.0
            || self.bob.moving()
            || self.rise > 0.0
            || self.drops.iter().any(|d| *d >= 0.0)
            || self.fluid.as_ref().is_some_and(|f| f.quiet < FLUID_QUIET_S)
            || !self.throttle.settled(self.sig.throttle, 1e-3)
            || !self.brake.settled(self.sig.brake, 1e-3)
            || !self.slug_x.settled((-self.sig.g_lat / 1.5).clamp(-1.0, 1.0), 1e-3)
            || !self
                .slug_len
                .settled((self.sig.g_long.abs() / 1.2).clamp(0.0, 1.0), 1e-3)
    }
}

impl KineticLiquidMetal {
    /// The machined housing (Blender), or a dark procedural stand-in.
    fn draw_housing(&self, p: &mut Painter<'_>, pal: &Palette) {
        match self.assets.housing {
            Some(h) => p.fill(&Shape::rect(FRAME), ImagePaint::new(h, FRAME)),
            None => {
                let ink = pal.roles.ink;
                p.fill(&Shape::circle(C, 268.0), pal.roles.oled_black.with_alpha(0.9));
                p.stroke(&Shape::circle(C, 268.0), ink.with_alpha(0.12), Stroke::rim_px(1.0));
                p.stroke(
                    &Shape::circle(C, AMPOULE_R + 8.0),
                    ink.with_alpha(0.3),
                    Stroke::rim_px(1.0),
                );
            }
        }
    }

    /// Etched rpm ticks between the cup bezel and the channel, numerals outside the channel,
    /// the redline span (from the shift point) in `shift`.
    fn draw_scale(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let shift_f = if self.sig.max_rpm > 1.0 {
            (self.sig.shift_rpm / self.sig.max_rpm).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let style = TextStyle::new(self.faces.label, NUMERAL_CAP)
            .paint(roles.ink.fade(0.78))
            .align(Align::Center, VAlign::CapMiddle);
        let hot = style.paint(pal.shift);
        let mut digits = [0u8; 2];
        for tick in &self.ticks[..self.n_ticks] {
            let a = self.channel.angle_at(tick.frac);
            let major = tick.label > 0 || tick.frac == 0.0;
            let r0 = if major { TICK_R[0] } else { TICK_R[1] };
            let (p0, p1) = (Vec2::polar(C, r0, a), Vec2::polar(C, TICK_R[2], a));
            let red = tick.frac >= shift_f - 1e-4;
            // Engraved: a dark groove, then a 1 px lit lip on the light side.
            p.fill(
                &Shape::line(p0, p1, if major { 4.0 } else { 3.0 }),
                roles.oled_black.with_alpha(0.85),
            );
            let lip = if red {
                pal.shift.fade(0.95)
            } else {
                roles.ink.fade(if major { 0.7 } else { 0.45 })
            };
            let n = Vec2::from_angle(a + PI * 0.5) * 0.8;
            p.fill(&Shape::line(p0 + n, p1 + n, if major { 1.6 } else { 1.2 }), lip);
            if tick.label > 0 {
                let at = Vec2::polar(C, NUMERAL_R, a);
                let s = digits_str(tick.label, &mut digits);
                p.text(at, s, if red { &hot } else { &style });
            }
        }
    }

    /// The mercury column: the Blender render revealed along the arc to the live fraction
    /// (round meniscus), the meniscus glint and, at the limiter, its warm swell.
    fn draw_column(&self, p: &mut Painter<'_>, pal: &Palette) {
        let f = self.channel.fraction();
        let start = deg(START_DEG);
        let sweep = deg(SWEEP_DEG) * f;
        let hot = self.channel.limiter();
        match self.assets.mercury {
            Some(col) => {
                p.fill(
                    &Shape::arc(C, CHANNEL_R, COLUMN_R * 2.0, start, sweep.max(1e-3), Cap::Round),
                    ImagePaint::new(col, CORE),
                );
            }
            None => {
                let mat = LiquidMetal::from_palette(pal);
                p.fill(
                    &Shape::arc(C, CHANNEL_R, COLUMN_R * 2.0, start, sweep.max(1e-3), Cap::Round),
                    mat.tube_bands(C, CHANNEL_R - COLUMN_R, CHANNEL_R + COLUMN_R),
                );
            }
        }
        // The meniscus: a glint towards the light, and the steady warm swell on the limiter.
        let a = start + sweep;
        let tip = Vec2::polar(C, CHANNEL_R, a);
        let ahead = Vec2::from_angle(a + PI * 0.5);
        let to_light = Vec2::from_angle(self.light.angle());
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            let g = tip + ahead * (COLUMN_R * 0.35) + to_light * (COLUMN_R * 0.35);
            p.fill(
                &Shape::circle(g, 7.0),
                Gradient::radial(g, 7.0)
                    .stop(0.0, pal.roles.ink.fade(0.55))
                    .stop(1.0, pal.roles.ink.fade(0.0)),
            );
            if hot > 0.004 {
                let r = COLUMN_R * (1.6 + 0.5 * hot);
                p.fill(
                    &Shape::circle(tip, r),
                    Gradient::radial(tip, r)
                        .stop(0.0, pal.shift.fade(0.55 * hot))
                        .stop(0.45, pal.shift.fade(0.2 * hot))
                        .stop(1.0, pal.shift.fade(0.0)),
                );
            }
        });
        if hot > 0.004 {
            p.layer(LayerOptions::bloom(), |p| {
                p.fill(&Shape::circle(tip, COLUMN_R * 0.7), pal.shift.fade(0.5 * hot));
            });
        }
    }

    /// Capillary droplets running down to the pool.
    fn draw_capillary(&self, p: &mut Painter<'_>, pal: &Palette) {
        let mat = LiquidMetal::from_palette(pal);
        let to_light = Vec2::from_angle(self.light.angle());
        for d in self.drops.iter().copied().filter(|d| *d >= 0.0) {
            // Ease in: the droplet pinches off slowly, then runs.
            let u = d * d * (3.0 - 2.0 * d);
            let c = self.capillary_at(u);
            let r = 4.5 + 1.5 * (1.0 - d);
            p.fill(&Shape::circle(c, r), mat.bead(c, r, to_light));
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                p.fill(
                    &Shape::circle(c, r * 2.2),
                    Gradient::radial(c, r * 2.2)
                        .stop(0.0, pal.shift.fade(0.35))
                        .stop(1.0, pal.shift.fade(0.0)),
                );
            });
        }
    }

    /// The pool body polygon (surface points then two points far below), into `pts`.
    fn pool_polygon(&self, pts: &mut [Vec2; SURF_PTS + 2]) {
        let x0 = -AMPOULE_R - 2.0;
        let x1 = AMPOULE_R + 2.0;
        for (i, q) in pts.iter_mut().take(SURF_PTS).enumerate() {
            let x = x0 + (x1 - x0) * i as f32 / (SURF_PTS - 1) as f32;
            *q = vec2(x, self.surface_y(x));
        }
        pts[SURF_PTS] = vec2(x1, C.y + AMPOULE_R + 4.0);
        pts[SURF_PTS + 1] = vec2(x0, C.y + AMPOULE_R + 4.0);
    }

    /// The mercury pool: the Blender mercury lens as the body at full strength, the
    /// live GPU fluid, the 2.5D top surface in the ComfyUI chrome plate, its softbox line and
    /// glint.
    fn draw_pool(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let mat = LiquidMetal::from_palette(pal);
        let mut body = [Vec2::ZERO; SURF_PTS + 2];
        self.pool_polygon(&mut body);
        let bowl = Rect::from_center_size(C, Vec2::splat(AMPOULE_R * 2.0));
        let level = self.level();
        let bottom = C.y + AMPOULE_R;
        p.scoped(|p| {
            p.clip(bowl, AMPOULE_R);
            let shape = Shape::Polygon { points: &body };
            match self.assets.mercury {
                // The Blender mercury lens, revealed under the live surface.
                Some(m) => {
                    p.fill(&shape, ImagePaint::new(m, CORE));
                    // Volume: a dark mirror under the meniscus, deepening towards the bottom, so the
                    // surface band and the live fluid are the light in the pool.
                    p.fill(
                        &shape,
                        Gradient::linear(vec2(0.0, level), vec2(0.0, bottom))
                            .stop(0.0, roles.oled_black.with_alpha(0.1))
                            .stop(0.3, roles.oled_black.with_alpha(0.25))
                            .stop(1.0, roles.oled_black.with_alpha(0.7)),
                    );
                }
                None => {
                    p.fill(
                        &shape,
                        mat.depth_bands(vec2(0.0, level), vec2(0.0, 1.0), bottom - level),
                    );
                    p.fill(
                        &shape,
                        Gradient::linear(vec2(0.0, level + 8.0), vec2(0.0, bottom))
                            .stop(0.0, roles.oled_black.with_alpha(0.0))
                            .stop(1.0, roles.oled_black.with_alpha(0.7)),
                    );
                }
            }
            // The live fluid: light moving inside the mercury.
            if let Some(f) = self.fluid.as_ref() {
                p.scoped(|p| {
                    p.set_blend(BlendMode::Add);
                    p.fill(&shape, ImagePaint::new(f.dye, FLUID_RECT));
                });
            }
            // The visible top surface: a thin ellipse above the surface line.
            let half = self.chord().max(8.0);
            let mut top = [Vec2::ZERO; SURF_PTS * 2];
            for i in 0..SURF_PTS {
                let x = -half + 2.0 * half * i as f32 / (SURF_PTS - 1) as f32;
                let k = (1.0 - (x / half) * (x / half)).max(0.0).sqrt();
                top[i] = vec2(x, self.surface_y(x));
                top[SURF_PTS * 2 - 1 - i] = vec2(x, self.surface_y(x) - SURFACE_H * k);
            }
            let surf = Shape::Polygon { points: &top };
            // The meniscus seen from slightly above: a dark mirror with one soft specular band
            // across it (the softbox), falling off to black at the glass wall. No hard edges.
            let tilt = self.surface.tilt();
            let down = vec2(-tilt.sin(), tilt.cos());
            let along = vec2(tilt.cos(), tilt.sin());
            let mid = vec2(0.0, self.surface_y(0.0));
            p.fill(
                &surf,
                Gradient::linear(mid - down * SURFACE_H, mid)
                    .stop(0.0, mat.floor)
                    .stop(0.4, mat.floor.lerp(mat.falloff, 0.5))
                    .stop(0.62, mat.softbox.fade(0.85))
                    .stop(0.8, mat.falloff)
                    .stop(1.0, mat.falloff.lerp(mat.floor, 0.5)),
            );
            p.fill(
                &surf,
                Gradient::linear(mid - along * half, mid + along * half)
                    .stop(0.0, roles.oled_black.with_alpha(0.9))
                    .stop(0.3, roles.oled_black.with_alpha(0.0))
                    .stop(0.7, roles.oled_black.with_alpha(0.0))
                    .stop(1.0, roles.oled_black.with_alpha(0.9)),
            );
            // A soft glint on the band, under the light.
            let to_light = Vec2::from_angle(self.light.angle());
            let spec_x = (to_light.x * 0.45 * half).clamp(-0.6 * half, 0.6 * half);
            let g = vec2(spec_x, self.surface_y(spec_x) - SURFACE_H * 0.38);
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                p.fill(
                    &Shape::circle(g, 14.0),
                    Gradient::radial(g, 14.0)
                        .stop(0.0, mat.specular.fade(0.55))
                        .stop(1.0, mat.specular.fade(0.0)),
                );
            });
        });
    }

    /// Rank 1: the gear floating on the pool over a dark pad, with the old glyph sinking on a
    /// change.
    fn draw_gear(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        // The surface under the glyph: the pad stops at its highest point (it never darkens the
        // meniscus), the glyph at its lowest (a tilted pool never cuts it).
        let half = GEAR_CAP * 0.4;
        let (ya, yb) = (self.surface_y(-half), self.surface_y(half));
        let top = C.y - AMPOULE_R;
        let pad_clip = Rect::from_points(vec2(-AMPOULE_R, top), vec2(AMPOULE_R, ya.min(yb) - SURFACE_H));
        let above = Rect::from_points(vec2(-AMPOULE_R, top), vec2(AMPOULE_R, ya.max(yb) - 2.0));
        let lock = self.lock.level();
        let color = self.gear.color(pal);
        p.scoped(|p| {
            p.clip(pad_clip, 0.0);
            // A feathered black pad behind the glyph: the cup floor and the dome's sheen never
            // compete with rank 1. (A radial gradient, not a Gaussian shadow: one cheap draw
            // instead of a blur pass.)
            let r = GEAR_CAP * 0.72;
            p.fill(
                &Shape::circle(GEAR_C, r),
                Gradient::radial(GEAR_C, r)
                    .stop(0.0, roles.oled_black.with_alpha(GEAR_PAD))
                    .stop(0.55, roles.oled_black.with_alpha(GEAR_PAD * 0.85))
                    .stop(1.0, roles.oled_black.with_alpha(0.0)),
            );
        });
        p.scoped(|p| {
            p.clip(above, 0.0);
            if self.sink_t >= 0.0 {
                // The old glyph shrinks to 0.92 and sinks under the surface, already a third of
                // the way down and dimmed on the change frame, so it never stacks on the
                // entering glyph.
                let k = ((self.sink_t + SINK_S / 3.0) / SINK_S).clamp(0.0, 1.0);
                let style = TextStyle::new(self.faces.gear, GEAR_CAP * SINK_SCALE)
                    .paint(color.fade(SINK_ALPHA * (1.0 - k)))
                    .align(Align::Center, VAlign::CapMiddle);
                p.text(GEAR_C + vec2(0.0, SINK_PX * k), gear_str(self.sinking), &style);
            }
            self.gear.draw(p, GEAR_C, self.faces.gear, GEAR_CAP, pal);
            let glow = color.fade(0.12 + 0.3 * lock + self.gear.flash() * 0.5);
            p.layer(LayerOptions::bloom(), |p| {
                self.gear.draw_with(p, GEAR_C, self.faces.gear, GEAR_CAP, glow);
            });
        });
    }

    /// The THR / BRK test tubes: coloured liquid (the chrome plate tinted) filling from the
    /// bottom with a convex meniscus.
    fn draw_tubes(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let label = TextStyle::new(self.faces.label, self.micro_cap)
            .paint(roles.ink.fade(0.8))
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapTop);
        let h = TUBE_Y[1] - TUBE_Y[0];
        for (x, v, color, name) in [
            (TUBE_X[0], self.throttle.value(), roles.go, "THR"),
            (TUBE_X[1], self.brake.value(), roles.warning, "BRK"),
        ] {
            let v = v.clamp(0.0, 1.0);
            if v > 0.004 {
                let fh = (h * v).max(TUBE_BORE * 2.0);
                let fill = Rect::from_xywh(x - TUBE_BORE, TUBE_Y[1] - fh + TUBE_BORE, TUBE_BORE * 2.0, fh);
                let shape = Shape::round_rect(fill, TUBE_BORE);
                match self.assets.chrome {
                    Some(chrome) => {
                        let mut paint = ImagePaint::new(
                            chrome,
                            Rect::from_xywh(x - 60.0, -60.0 - self.chrome_phase * 0.2, 120.0, 240.0),
                        )
                        .tint(color.lerp(roles.ink, 0.25));
                        paint.wrap = ImageWrap::Repeat;
                        p.fill(&shape, color.fade(0.55));
                        p.scoped(|p| {
                            p.set_blend(BlendMode::Add);
                            p.fill(&shape, paint);
                        });
                    }
                    None => p.fill(&shape, color.fade(0.85)),
                }
                // Tube shading: dark at both walls, a lit stripe towards the light.
                p.fill(
                    &shape,
                    Gradient::linear(vec2(x - TUBE_BORE, 0.0), vec2(x + TUBE_BORE, 0.0))
                        .stop(0.0, roles.oled_black.with_alpha(0.55))
                        .stop(0.3, roles.oled_black.with_alpha(0.0))
                        .stop(0.7, roles.oled_black.with_alpha(0.0))
                        .stop(1.0, roles.oled_black.with_alpha(0.65)),
                );
                p.scoped(|p| {
                    p.set_blend(BlendMode::Add);
                    let top = vec2(x, fill.min.y + TUBE_BORE);
                    p.fill(
                        &Shape::circle(top, TUBE_BORE * 2.4),
                        Gradient::radial(top, TUBE_BORE * 2.4)
                            .stop(0.0, color.fade(0.3 * v))
                            .stop(1.0, color.fade(0.0)),
                    );
                });
            }
            p.text(vec2(x, TUBE_Y[1] + 30.0), name, &label);
        }
    }

    /// The G spirit-level vial: a mercury slug whose position is the felt lateral force and
    /// whose length grows with longitudinal G.
    fn draw_vial(&self, p: &mut Painter<'_>, pal: &Palette) {
        let mat = LiquidMetal::from_palette(pal);
        let mid = (VIAL_X[0] + VIAL_X[1]) * 0.5;
        let span = (VIAL_X[1] - VIAL_X[0]) * 0.5 - VIAL_BORE;
        let len = 22.0 + 40.0 * self.slug_len.value().clamp(0.0, 1.0);
        let cx = mid + self.slug_x.value().clamp(-1.0, 1.0) * (span - len * 0.5).max(0.0);
        let r = Rect::from_center_size(vec2(cx, VIAL_Y), vec2(len + VIAL_BORE * 2.0, VIAL_BORE * 2.0));
        let shape = Shape::round_rect(r, VIAL_BORE);
        // A solid chrome slug: a cylinder seen side on (dark rims, the softbox band above the
        // middle, the horizon line below), with a hard specular streak.
        let (top, bot) = (VIAL_Y - VIAL_BORE, VIAL_Y + VIAL_BORE);
        p.fill(
            &shape,
            Gradient::linear(vec2(cx, top), vec2(cx, bot))
                .stop(0.0, mat.floor)
                .stop(0.22, mat.softbox)
                .stop(0.42, mat.falloff)
                .stop(0.7, mat.horizon)
                .stop(0.86, mat.lower)
                .stop(1.0, mat.floor),
        );
        let streak = Rect::from_center_size(vec2(cx, top + VIAL_BORE * 0.45), vec2(len + VIAL_BORE, 2.5));
        p.fill(&Shape::round_rect(streak, 1.25), mat.specular.fade(0.95));
        // The centre mark, etched.
        p.fill(
            &Shape::line(vec2(mid, VIAL_Y - 22.0), vec2(mid, VIAL_Y - 14.0), 2.0),
            pal.roles.ink.fade(0.6),
        );
        p.fill(
            &Shape::line(vec2(mid, VIAL_Y + 14.0), vec2(mid, VIAL_Y + 22.0), 2.0),
            pal.roles.ink.fade(0.6),
        );
    }

    /// Rank 1: the eleven beads. The rendered mercury beads are tinted by the stage colour and
    /// glow from inside; only they strobe.
    fn draw_beads(&self, p: &mut Painter<'_>, pal: &Palette) {
        let lit = |i: usize| self.bead_color(i, pal);
        p.scoped(|p| {
            p.set_blend(BlendMode::Multiply);
            for i in 0..BEADS {
                if let Some(c) = lit(i) {
                    p.fill(
                        &Shape::circle(bead_center(i), BEAD_R + 0.5),
                        c.lerp(pal.roles.ink, 0.15).with_alpha(1.0).fade(c.a.max(0.3)),
                    );
                }
            }
        });
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            for i in 0..BEADS {
                if let Some(c) = lit(i) {
                    let b = bead_center(i);
                    let r = BEAD_R * 2.6;
                    p.fill(
                        &Shape::circle(b, r),
                        Gradient::radial(b, r)
                            .stop(0.0, c.fade(0.55))
                            .stop(0.35, c.fade(0.22))
                            .stop(0.7, c.fade(0.04))
                            .stop(1.0, c.fade(0.0)),
                    );
                }
            }
        });
        p.layer(LayerOptions::bloom(), |p| {
            for i in 0..BEADS {
                if let Some(c) = lit(i) {
                    let b = bead_center(i);
                    p.fill(
                        &Shape::circle(b, BEAD_R * 0.8),
                        Gradient::radial(b - vec2(2.5, 2.5), BEAD_R)
                            .stop(0.0, c.lerp(pal.roles.ink.with_alpha(c.a), 0.45))
                            .stop(1.0, c.fade(0.6)),
                    );
                }
            }
        });
        if self.assets.housing.is_none() {
            let mat = LiquidMetal::from_palette(pal);
            let to_light = Vec2::from_angle(self.light.angle());
            for i in 0..BEADS {
                if lit(i).is_none() {
                    let b = bead_center(i);
                    p.fill(&Shape::circle(b, BEAD_R), mat.bead(b, BEAD_R, to_light));
                }
            }
        }
    }

    /// Rank 2 speed, the G and slip readouts, labels and the logo.
    fn draw_readouts(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let style = TextStyle::new(self.faces.speed, SPEED_CAP)
            .paint(roles.ink)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        let value = self.speed.value();
        // A fixed three-cell field: the digits never re-centre as the speed crosses 10 or 100.
        let cells = p.number(SPEED_C, value, 3, &style, None);
        let unit = TextStyle::new(self.faces.label, self.micro_cap)
            .paint(roles.ink.fade(0.75))
            .tracking(self.tracking)
            .align(Align::Left, VAlign::Baseline);
        p.text(
            vec2(cells.max.x + 14.0, SPEED_C.y + SPEED_CAP * 0.5),
            self.sig.unit.label(),
            &unit,
        );

        let value_style = TextStyle::new(self.faces.metric, 40.0)
            .paint(roles.ink)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        let label = TextStyle::new(self.faces.label, self.micro_cap)
            .paint(roles.ink.fade(0.75))
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapTop);
        let g = (self.sig.g_lat * self.sig.g_lat + self.sig.g_long * self.sig.g_long).sqrt();
        let mut buf = [0u8; 8];
        p.text(G_READ, fixed2(g, &mut buf), &value_style);
        p.text(G_READ + vec2(0.0, 32.0), "G", &label);
        let slip = if self.sig.slip_deg.is_finite() {
            self.sig.slip_deg.abs()
        } else {
            0.0
        };
        let slip_style = if slip > SLIP_CAUTION_DEG {
            value_style.paint(roles.caution)
        } else {
            value_style
        };
        let mut digits = [0u8; 4];
        let s = deg_str(slip.round().min(99.0) as u8, &mut digits);
        p.text(SLIP_READ, s, &slip_style);
        p.text(SLIP_READ + vec2(0.0, 32.0), "SLIP", &label);

        let zone = Rect::from_center_size(LOGO_C, vec2(72.0, 32.0));
        logo_zone(p, zone, &self.logo, self.faces.wide, LogoVariant::Dial, pal);
    }
}

/// The glyph for a gear (no allocation).
fn gear_str(g: fh6_kit::Gear) -> &'static str {
    const DIGITS: [&str; 11] = ["N", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"];
    match g {
        fh6_kit::Gear::Reverse => "R",
        fh6_kit::Gear::Neutral => "N",
        fh6_kit::Gear::Forward(n) => DIGITS.get(usize::from(n)).copied().unwrap_or("N"),
    }
}

/// `n` (0..=99) as decimal digits in `buf`.
fn digits_str(n: u8, buf: &mut [u8; 2]) -> &str {
    let n = n.min(99);
    let len = if n >= 10 {
        buf[0] = b'0' + n / 10;
        buf[1] = b'0' + n % 10;
        2
    } else {
        buf[0] = b'0' + n;
        1
    };
    core::str::from_utf8(&buf[..len]).unwrap_or("")
}

/// `n` (0..=99) followed by a degree sign, in `buf`.
fn deg_str(n: u8, buf: &mut [u8; 4]) -> &str {
    let mut d = [0u8; 2];
    let len = digits_str(n, &mut d).len();
    buf[..len].copy_from_slice(&d[..len]);
    buf[len..len + 2].copy_from_slice("°".as_bytes());
    core::str::from_utf8(&buf[..len + 2]).unwrap_or("")
}

/// `v` (0..9.99) with two decimals, in `buf`.
fn fixed2(v: f32, buf: &mut [u8; 8]) -> &str {
    let c = (v.clamp(0.0, 9.99) * 100.0).round() as u32;
    buf[0] = b'0' + (c / 100) as u8;
    buf[1] = b'.';
    buf[2] = b'0' + ((c / 10) % 10) as u8;
    buf[3] = b'0' + (c % 10) as u8;
    core::str::from_utf8(&buf[..4]).unwrap_or("")
}

/// Loads `name` from `assets/clusters/kinetic_liquid_metal/` when the assets folder is known and
/// the file exists (the cluster draws its procedural look otherwise).
fn load_asset(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join("kinetic_liquid_metal").join(name);
    if !path.is_file() {
        return None;
    }
    setup.images.load_file(setup.device, setup.queue, &path, None).ok()
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(KineticLiquidMetal::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_stays_inside_the_cockpit_envelope() {
        let env = Tokens::default().layout.cockpit_envelope;
        let inside = |p: Vec2, what: &str| assert!(env.contains(p), "{what} {p:?} outside {env:?}");
        for i in 0..BEADS {
            let b = bead_center(i);
            inside(b - Vec2::splat(BEAD_R), "bead");
            inside(b + Vec2::splat(BEAD_R), "bead");
        }
        inside(C - vec2(0.0, CHANNEL_R + TUBE_R), "channel top");
        inside(C - vec2(CHANNEL_R + TUBE_R, 0.0), "channel left");
        inside(C + vec2(CHANNEL_R + TUBE_R, 0.0), "channel right");
        inside(SPEED_C + vec2(0.0, SPEED_CAP * 0.5), "speed baseline");
        for x in TUBE_X {
            inside(vec2(x, TUBE_Y[0] - TUBE_BORE), "tube top");
            inside(vec2(x, TUBE_Y[1] + 30.0 + 20.0), "tube label");
        }
        inside(vec2(VIAL_X[1] + VIAL_BORE, VIAL_Y), "vial");
        inside(SLIP_READ + vec2(60.0, 54.0), "slip readout");
        inside(LOGO_C - vec2(48.0, 22.0), "logo");
        // The numerals sit outside the channel and inside the envelope.
        for a in [deg(START_DEG), deg(START_DEG + SWEEP_DEG), deg(270.0)] {
            inside(Vec2::polar(C, NUMERAL_R + NUMERAL_CAP, a), "numeral");
        }
    }

    #[test]
    fn hood_fallback_fits_the_hood_envelope() {
        let t = Tokens::default();
        let (cockpit, hood) = (t.layout.cockpit_envelope, t.layout.hood_envelope);
        for corner in [
            cockpit.min,
            cockpit.max,
            vec2(cockpit.min.x, cockpit.max.y),
            vec2(cockpit.max.x, cockpit.min.y),
        ] {
            let q = corner * HOOD_SCALE + HOOD_SHIFT;
            assert!(hood.expand(1.0).contains(q), "{q:?} outside {hood:?}");
        }
    }

    #[test]
    fn the_speed_clears_the_ampoule_and_the_gear_rides_the_pool() {
        // The speed's cap top is below the ampoule's cup (R 146 + the bezel); the gear's baseline
        // sits on the pool at rest; the risen pool stays under the glyph's middle.
        const {
            assert!(SPEED_C.y - SPEED_CAP * 0.5 >= C.y + 146.0 + 4.0);
            assert!(GEAR_C.y + GEAR_CAP * 0.5 - POOL_REST_Y <= 1.0);
            assert!(GEAR_C.y + GEAR_CAP * 0.5 - POOL_REST_Y >= -1.0);
            assert!(POOL_REST_Y - POOL_RISE_PX > GEAR_C.y);
        }
        // The bead strip is <= 42 px tall (it strobes).
        let top = bead_center(5).y - BEAD_R;
        let bottom = bead_center(0).y + BEAD_R;
        assert!(bottom - top <= 42.0);
    }

    #[test]
    fn formatting_helpers_do_not_allocate_and_read_right() {
        let mut b2 = [0u8; 2];
        assert_eq!(digits_str(7, &mut b2), "7");
        assert_eq!(digits_str(12, &mut b2), "12");
        let mut b4 = [0u8; 4];
        assert_eq!(deg_str(27, &mut b4), "27°");
        let mut b8 = [0u8; 8];
        assert_eq!(fixed2(0.964, &mut b8), "0.96");
        assert_eq!(gear_str(fh6_kit::Gear::Forward(10)), "10");
    }

    #[test]
    fn the_bob_settles() {
        let mut b = Bob::default();
        b.kick(BOB_KICK);
        let mut peak: f32 = 0.0;
        for _ in 0..600 {
            b.update(1.0 / 60.0);
            peak = peak.max(b.x.abs());
        }
        assert!(peak > 4.0 && peak < 20.0, "peak {peak}");
        assert!(!b.moving());
    }
}
