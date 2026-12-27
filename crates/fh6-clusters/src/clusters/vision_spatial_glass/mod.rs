//! Vision Spatial Glass (`ClusterTheme::VisionSpatialGlass`), catalog row 2: the lead of the
//! Apple Vision category, in the Liquid Glass family, cockpit only.
//!
//! A frameless spatial stack at four depths, floating in a dim visionOS sky: two glass wings toed
//! in towards the driver, a clear front pane with the gear and the speed, a glass attitude puck
//! hovering under it, and a glass blade of 15 shift pods frontmost. Behind them all runs the rev
//! tunnel: 16 rounded rings receding to a vanishing point behind the pane, which fill from the
//! back to the front as the engine winds up, so the limiter is the ring nearest the driver.
//! Research: `RESEARCH.md`. Board: Penpot page `07 · VisionSpatialGlass`, the v5 row ("spatial
//! portal", 29 Nov: boards `v5 · 01 idle` to `v5 · 05 what changed from v4`).
//!
//! Zone table (local 4K px round the anchor, y down; the envelope is x −720..720, y −320..240):
//!
//! | Zone | Outline | Where | Glass (rise / edge / base) | Holds |
//! |---|---|---|---|---|
//! | Sky | horizon and floor glow | horizon through the vanishing point (0, −45) | – | ambient: tilts with felt G |
//! | Rev tunnel | 16 rounded-rect rings framing the pane | centred on (0, −45); scale 0.42 to 1, nearest 700 × 270 half size, radius 90 | – | rank 3: rpm, back to front; unlit rings are corner nodes only |
//! | Wings | tapered capsules, toed in | x ±296..±700 at y 24, half height 60 inside, 84 outside | 20 / 30 / 8 | rank 3–5: the rpm ribbon under the glass (x ±330..±650, y 30), numerals over it, "RPM ×1000" (left), the logo zone (right) |
//! | Front pane | rounded rect | x −280..280, y −246..150, radius 72 | 28 / 24 / 14 | rank 1: the gear (cap 236) in the lower half; rank 2: the speed (cap 64) over it, the unit beside it |
//! | Puck | disc | (0, 170), r 54 | dome 16 / whole / 8 | rank 4: felt G bead, brake caution arcs, slip halo |
//! | Blade | pill | x −520..520, y −312..−268 | dome 22 / whole / 4 | rank 1: 15 shift pods, outside-in |
//!
//! Draw order: sky, tunnel, black cores under the pane and the puck, lights (gear, speed, puck
//! bead, wing ribbons, pods), all the glass in one layer (glass cannot bend glass), then the wing labels and
//! numerals and the rims' glints over the glass, crisp, where no rim bends them.
//!
//! Signature moments:
//! - **Limiter:** the blade turns red and holds, and a white core flashes at 10 Hz in the pod over
//!   the gear, lit from the limiter's first frame (`common::shift::LimiterLamps`). The lit tunnel,
//!   the gear's glow, the rev bars and the wings' outer slab edges are the same red, steady.
//! - **Z-hop upshift:** a glint lights the wings' rims, then the pane's 40 ms later, then the
//!   blade's 40 ms after that; the pane recedes 6 px and the new gear enters from 1.12.
//! - **Depth:** felt lateral G shears the stack by 0/6/12/18 px per g (wings, pane, puck,
//!   blade) and the tunnel and sky the other way, so depth is read, not drawn.
//! - **Show:** the panes materialise back to front over the tokens' materialise time.
//!
//! Telemetry: rpm and the car's idle, shift and limiter rpm (tunnel, numerals, pods), gear and
//! speed (pane), felt G (parallax, horizon tilt, puck bead and tilt), brake (puck caution arcs),
//! body slip (puck halo) and a yaw rate derived from lateral G over speed (wing toe ±2°). Pitch,
//! roll and the game's angular velocity are not verified in the golden packets, so they are not
//! read (`RESEARCH.md`).
use crate::clusters::liquid_glass::{self, aim_studio, studio_glass};
use crate::common::hero_gear::HeroGear;
use crate::common::shift::{LimiterCore, LimiterCue, LimiterLamps};
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use core::f32::consts::{FRAC_PI_2, PI};
use fh6_kit::cluster::{Gear, Setup};
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::math::Affine;
use fh6_kit::optics::absorption_coefficient;
use fh6_kit::shape::Outline;
use fh6_kit::{
    deg, vec2, Align, BlendMode, Cap, Cluster, Color, FontId, FontRole, FrameInput, Glow, Gradient, ImageId,
    LayerOptions, Layout, LimiterStyle, Logo, OpticalGlass, Painter, Palette, Piece, Rect, Shape, Signals, Smoothed,
    Spring, SpringSpec, Stroke, TextStyle, Tokens, Tween, VAlign, Vec2,
};

/// Rings in the rev tunnel.
const RINGS: usize = 16;
/// Shift pods on the blade (catalog brief).
const PODS: usize = 15;
/// Scale of the farthest ring against the nearest, and the exponent that spaces them (board
/// v5): the farthest ring sits just outside the pane, so all 16 frame it and the whole rev range
/// shows; the tunnel's deeper part runs on, unseen, behind the pane to the vanishing point.
const RING_FAR: f32 = 0.42;
const RING_POW: f32 = 1.25;
/// Stroke of the farthest and the nearest ring (px).
const RING_STROKE: (f32, f32) = (2.0, 6.0);
/// An unlit ring is no outline (board v5), only a node of light at each of its four corners on
/// the rails: light share of the farthest and the nearest node, and their radii (px).
const NODE_LEVEL: (f32, f32) = (0.10, 0.18);
const NODE_R: (f32, f32) = (1.2, 2.8);
/// Brightness of the lit tunnel (rank 3) as a share of its colour, so the gear outshines it.
const TUNNEL_LEVEL: f32 = 0.75;
/// The ring the rpm is reaching (the head of the fill) burns brighter than the rest, leaning this
/// far to white, and this much wider (still under the speed, rank 2), so the tunnel reads as a gauge at a glance and not as decor.
const HEAD_LEVEL: f32 = 0.85;
const HEAD_WHITE: f32 = 0.3;
const HEAD_WIDEN: f32 = 2.0;
/// Light of a wing numeral the rpm has passed, as a share of its ring's colour leaned to white.
const NUMERAL_LIT: f32 = 0.9;
/// Board v3's tubes of light: the hot core on the rings nearer than `CORE_FROM` of the depth, and
/// the depth fog's share at the far end.
const RING_CORE_LEVEL: f32 = 0.55;
const CORE_FROM: f32 = 0.65;
const FOG_FAR: f32 = 0.55;
/// The gear-change warp: one ring of light from the vanishing point to the driver over
/// `WARP_S`, at `WARP_LEVEL`, widening by `WARP_WIDEN` px as it nears.
const WARP_S: f32 = 0.22;
const WARP_LEVEL: f32 = 0.9;
const WARP_WIDEN: f32 = 6.0;
/// How far the kit's bloom spreads past a lit stroke (measured with `visual-review stretch` on the
/// redline frame: light of 4 of 255 still 150 px out). Rings nearer the envelope than this are drawn
/// without bloom, so no light reaches past the envelope plus 40 px.
const BLOOM_REACH: f32 = 160.0;
/// The gear's wide glow in the tunnel's colour (board v3), as a share of that colour, and its
/// radius as a share of the gear's cap.
const GEAR_GLOW: f32 = 0.1;
const GEAR_GLOW_R: f32 = 0.7;
/// Lateral parallax per g of felt force (px): wings, pane, puck, blade; the tunnel and the sky
/// move the other way by `BACK_SHEAR`.
const SHEAR: [f32; 4] = [0.0, 6.0, 12.0, 18.0];
const BACK_SHEAR: f32 = -6.0;
/// Period of the parallax spring (s): ω 12 rad/s, critically damped (catalog brief).
const SHEAR_PERIOD: f32 = 2.0 * PI / 12.0;
/// Felt G at which the parallax, the horizon tilt and the puck reach their limits.
const G_LIMIT: f32 = 1.5;
/// Horizon tilt per g of felt lateral force (degrees).
const HORIZON_TILT: f32 = 4.0;
/// Reach of the puck's bead per g (px) and its limit: the bead's glow (0.36 of the puck radius) and
/// its slip halo stay inside the 54 px rim.
const BEAD_PER_G: f32 = 40.0;
const BEAD_REACH: f32 = 32.0;
/// Wing toe from the derived yaw rate: ±2° at `YAW_FULL` rad/s, as the change it makes to the
/// outer half height (px per degree at the wing's 260 px length).
const YAW_FULL: f32 = 0.6;
const TOE_DEG: f32 = 2.0;
const TOE_PX_PER_DEG: f32 = 260.0 * PI / 180.0 * 0.5;
/// Speed under which the yaw rate is not derived (m/s): lateral G over a crawl is noise.
const YAW_MIN_SPEED: f32 = 3.0;
/// Standard gravity (m/s²).
const G0: f32 = 9.806_65;
/// Z-hop timeline (s): each layer's glint lights `HOP_STEP` after the one behind it and holds
/// for `GLINT_S`; the pane recedes `RECEDE_PX` over `RECEDE_S`.
const HOP_STEP: f32 = 0.04;
const GLINT_S: f32 = 0.02;
const HOP_S: f32 = 2.0 * HOP_STEP + GLINT_S;
const GLINT_LEVEL: f32 = 0.6;
const RECEDE_PX: f32 = 6.0;
const RECEDE_S: f32 = 0.2;
/// Opacity (linear) of the black core under the pane: the lit rings behind it still glow
/// faintly through, so the tunnel's vanishing point and its first rings stay readable (board
/// 02), while the digits keep their contrast.
const CORE_ALPHA: f32 = 0.92;
/// The dark channel under each wing's rpm ribbon: extra length at each end and half height (px).
const RIBBON_CORE: (f32, f32) = (12.0, 20.0);
/// The brightest a part that never changes may show on black (tokens
/// `motion.idle.staticLumaMaxPct` is 20%): labels, units, numerals and the logo. 0.178 keeps 4.5:1
/// on black ((0.178 + 0.05) / 0.05) and leaves room for the wing glass, whose reflection under the
/// labels adds about 0.02 (`static`, 29 Nov).
const STATIC_LUMA: f32 = 0.178;
/// On the limiter the lit tunnel steps this share dimmer than the pods, so the alarm outshines
/// the decoration of its own hue (the design critique and V10, 30 Nov).
const LIMITER_TUNNEL_DIM: f32 = 0.35;
/// How much the near rings' white hot cores dim on the limiter, so their peak stays under the
/// lit pods' light (rank 1).
const LIMITER_CORE_DIM: f32 = 0.6;
/// A step in an eased value smaller than any pixel shows (`animating`).
const SOFT_EPS: f32 = 1e-4;
/// A frame step this long (s) means the dash was hidden and the host skipped its updates
/// (PorscheAnalog's rule): it resumes as on its first frame.
const RESUME_DT: f32 = 0.09;
/// Cap height of the words and units (px): 9 mm on the 55-inch panel (0.317 mm per px). They are
/// in lower case, and Outfit's small letters are 19 px high: 23 arcmin at 0.9 m, 35 at 0.6 m.
const LABEL_CAP: f32 = 28.0;
/// Cap height of the tunnel's rpm numerals on the wings (px).
const NUMERAL_CAP: f32 = 28.0;
/// Glass thickness by size (WWDC25 "Meet Liquid Glass": larger shapes lens more): the pane
/// (560 × 396) 28 px, the wings (about 400 × 150) 20 px, the puck (108 px) 16 px.
const WING_THICK: f32 = 20.0;
/// See `WING_THICK`.
const PUCK_THICK: f32 = 16.0;
/// The widest digit's ink, as a fraction of the cap height (Outfit's 0).
const NUMERAL_ADVANCE: f32 = 0.82;
/// Half the width (px) of the dark behind the logo on the right wing.
const LOGO_POOL: f32 = 60.0;
/// The least clear space between two wing numerals (px).
const NUMERAL_GAP: f32 = 12.0;
/// The wings' rpm ribbons (board v5): light under the glass, filling outward from the pane. The
/// unlit track's light, the lit ribbon's light, its drawn halo (light share and extra height; the
/// ribbon runs too near the envelope's ends to bloom), and the radius of the white bead at its head.
const TRACK_LEVEL: f32 = 0.07;
const RIBBON_LEVEL: f32 = 0.9;
/// How much thicker the rev bars are on the limiter.
const RIBBON_LIMITER: f32 = 1.3;
const RIBBON_HALO: (f32, f32) = (0.22, 14.0);
const BEAD_R: f32 = 8.0;
/// Width of the rpm backlash (as the Liquid Glass pilot): wider than the engine's bounce on the
/// limiter, so the tunnel holds still there.
const REV_BAND: f32 = 60.0;
/// The strip's red on the limiter, as a share of `warning`'s light (Lead · Design, 2026-12-22).
const LIMITER_RED: f32 = 0.6;
/// The pod over the gear, whose white core is the only light that flashes on the limiter
/// ([`LimiterLamps`]), and that core.
const CORE_POD: usize = PODS / 2;
const LIMITER_CORE: LimiterCore = LimiterCore {
    hot: vec2(20.0, 10.0),
    sigma: 3.2,
};
/// The tunnel and the wings' edges on the limiter: the strip's red (`warning`), at this share of
/// its light. The rev bars take all of it (`draw_ribbons`).
const LIMITER_LINES: f32 = 0.8;
/// Brightness of the floor glow, the horizon and the clouds: ambient, far under the static cap.
const SKY_LEVEL: f32 = 0.05;
/// The stratus streaks over the horizon: x, height above the horizon (negative is up), half
/// length and brightness. They are flattened by `CLOUD_FLAT` and wrap `CLOUD_WRAP` px past the
/// envelope's ends, drifting `CLOUD_DRIFT` px per second per m/s of speed.
const CLOUDS: [(f32, f32, f32, f32); 4] = [
    (-520.0, -120.0, 300.0, 1.0),
    (-80.0, -160.0, 360.0, 0.8),
    (420.0, -110.0, 280.0, 1.0),
    (640.0, -175.0, 240.0, 0.7),
];
const CLOUD_FLAT: f32 = 0.09;
const CLOUD_WRAP: f32 = 260.0;
const CLOUD_DRIFT: f32 = 0.4;
/// Gap between the gear's clip and the top of the puck (px); the gear's foot rests 8 px above
/// the puck.
const GEAR_CLIP_GAP: f32 = 3.0;
/// Gap between the pane's side and where the horizon line has faded out (px).
const HORIZON_GAP: f32 = 16.0;
/// Room a streak keeps from the envelope's ends (px): the horizon tilt (at most 6°) moves its tip
/// by up to about 20 px.
const CLOUD_MARGIN: f32 = 24.0;
/// Speed streaks: light dashes that run along the tunnel's four corner rails towards the driver.
/// `STREAKS` per rail, each `STREAK_LEN` of the rail long; they cover the rail once in
/// `1 / (speed_ms * STREAK_RATE)` seconds (about 1.3 s at 40 m/s), so the tunnel flows with
/// the car's speed and stands still when it does.
const STREAKS: usize = 5;
const STREAK_LEN: f32 = 0.07;
const STREAK_RATE: f32 = 0.019;
const STREAK_LEVEL: f32 = 0.55;
/// Light of the faint rails the streaks run on.
const RAIL_IDLE: f32 = 0.035;
/// The four corner rails, as signs of the rail corner.
const RAIL_QUADS: [(f32, f32); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
/// Light of an unlit pod: a near-black slit (board v5's #151515), dimmed by light, not coverage.
const POD_UNLIT: f32 = 0.012;
/// The ribbon bead's warning halo on the limiter (light, radius as a multiple of `BEAD_R`).
const BEAD_WARN: (f32, f32) = (0.45, 2.2);
/// Speed under which the streaks stop (m/s).
const STREAK_MIN_SPEED: f32 = 0.5;
/// How much throttle lifts the floor glow, and how far the brake warms it to the warning red.
const FLOOR_THROTTLE: f32 = 0.9;
const FLOOR_BRAKE: f32 = 0.6;
/// Vertical squash of the floor glow: the floor seen at a grazing angle.
const FLOOR_SQUASH: f32 = 0.24;
/// Reach of the floor glow sideways, as a share of the envelope's half width.
const FLOOR_REACH: f32 = 0.72;

/// The cockpit geometry: the zone table above, as data.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    vanish: Vec2,
    /// Half size and corner radius of the nearest ring.
    ring_half: Vec2,
    ring_radius: f32,
    /// Each wing (left shown; the right is mirrored): the inner and outer centres of its tapered
    /// capsule, and the half heights there.
    wing_inner: Vec2,
    wing_outer: Vec2,
    wing_inner_r: f32,
    wing_outer_r: f32,
    pane: Rect,
    pane_radius: f32,
    core_inset: f32,
    gear_baseline: f32,
    gear_cap: f32,
    speed_baseline: f32,
    speed_cap: f32,
    puck: Vec2,
    puck_r: f32,
    blade: Rect,
    pod: Vec2,
    pod_first_x: f32,
    pod_pitch: f32,
    /// The rpm ribbon on each wing (left shown; the right is mirrored): its centre line's y, the
    /// x of its inner (idle) and outer (limiter) ends, its height.
    ribbon_y: f32,
    ribbon_in: f32,
    ribbon_out: f32,
    ribbon_h: f32,
    /// Cap middles of the numeral row (over the ribbon) and the label row (under it).
    numeral_y: f32,
    label_y: f32,
    /// Centres of the left wing's "RPM ×1000" and of the right wing's logo zone.
    label_x: f32,
    logo: Vec2,
    envelope: Rect,
}

const COCKPIT: Geom = Geom {
    vanish: vec2(0.0, -45.0),
    ring_half: vec2(700.0, 270.0),
    ring_radius: 90.0,
    wing_inner: vec2(-356.0, 24.0),
    wing_outer: vec2(-616.0, 24.0),
    wing_inner_r: 60.0,
    wing_outer_r: 84.0,
    pane: Rect {
        min: vec2(-280.0, -246.0),
        max: vec2(280.0, 150.0),
    },
    pane_radius: 72.0,
    core_inset: 22.0,
    gear_baseline: 108.0,
    gear_cap: 200.0,
    speed_baseline: -118.0,
    speed_cap: 92.0,
    puck: vec2(0.0, 170.0),
    puck_r: 54.0,
    blade: Rect {
        min: vec2(-520.0, -312.0),
        max: vec2(520.0, -268.0),
    },
    pod: vec2(54.0, 24.0),
    pod_first_x: -485.0,
    pod_pitch: 69.3,
    ribbon_y: 30.0,
    ribbon_in: -330.0,
    ribbon_out: -650.0,
    ribbon_h: 10.0,
    numeral_y: -2.0,
    label_y: 70.0,
    label_x: -480.0,
    logo: vec2(480.0, 70.0),
    envelope: Rect {
        min: vec2(-720.0, -320.0),
        max: vec2(720.0, 240.0),
    },
};

impl Geom {
    /// Scale of ring position `u` (0 the farthest ring, `RINGS − 1` the nearest; fractional in
    /// between) against the nearest ring.
    fn ring_scale(u: f32) -> f32 {
        let k = (u / (RINGS - 1) as f32).clamp(0.0, 1.0);
        RING_FAR + (1.0 - RING_FAR) * k.powf(RING_POW)
    }

    /// Half size and corner radius of ring `u`.
    fn ring(&self, u: f32) -> (Vec2, f32) {
        let s = Self::ring_scale(u);
        (self.ring_half * s, self.ring_radius * s)
    }

    /// Stroke width of ring `i`.
    fn ring_stroke(i: usize) -> f32 {
        Self::ring_stroke_at(i as f32)
    }

    /// Stroke width at ring position `u` (fractional between rings).
    fn ring_stroke_at(u: f32) -> f32 {
        let k = (u / (RINGS - 1) as f32).clamp(0.0, 1.0);
        RING_STROKE.0 + (RING_STROKE.1 - RING_STROKE.0) * k
    }

    /// The corner of the nearest ring the rails aim at: the middle of its corner arc, which every
    /// ring's corner shares the direction of, since they all scale about the vanishing point.
    fn rail_corner(&self) -> Vec2 {
        let inset = self.ring_radius * (1.0 - core::f32::consts::FRAC_1_SQRT_2);
        self.ring_half - Vec2::splat(inset)
    }

    /// True when ring position `u` can sit in a bloom layer: the bloom's reach round its outer
    /// edge, at the furthest backdrop shear, stays inside the envelope plus 40 px.
    fn ring_blooms(&self, u: f32) -> bool {
        let (half, _) = self.ring(u);
        let reach = Self::ring_stroke_at(u) * 0.5 + BLOOM_REACH;
        let slack = BACK_SHEAR.abs() * G_LIMIT;
        let outer = Rect::from_center_size(self.vanish, (half + Vec2::splat(reach)) * 2.0);
        let room = self.envelope.expand(40.0);
        outer.min.x - slack >= room.min.x
            && outer.max.x + slack <= room.max.x
            && outer.min.y >= room.min.y
            && outer.max.y <= room.max.y
    }

    /// The pod centres on the blade, left to right.
    fn pod_centers(&self) -> [Vec2; PODS] {
        let y = self.blade.center().y;
        core::array::from_fn(|i| vec2(self.pod_first_x + self.pod_pitch * i as f32, y))
    }

    /// The left-wing x of the ribbon at rev fraction `f` (0 idle at the inner end, 1 the limiter
    /// at the outer end).
    fn ribbon_x(&self, f: f32) -> f32 {
        self.ribbon_in + (self.ribbon_out - self.ribbon_in) * f.clamp(0.0, 1.0)
    }

    /// Left-wing x of the numeral for `n` thousand rpm on a car from `idle` to `max` rpm (over
    /// its place on the ribbon), or `None` when that rpm is off the ribbon.
    fn numeral_at(&self, n: i64, idle: f32, max: f32) -> Option<f32> {
        let span = (max - idle).max(1.0);
        let f = (n as f32 * 1000.0 - idle) / span;
        (f.is_finite() && (0.0..=1.0).contains(&f)).then(|| self.ribbon_x(f))
    }

    /// Every how many thousands the wings label (1, 2, 5 or 10): the smallest step whose
    /// numerals keep `NUMERAL_GAP` between neighbours, so a high-revving car's two-digit
    /// numerals never run into each other.
    fn numeral_step(&self, idle: f32, max: f32) -> i64 {
        let (first, last) = numeral_range(idle, max);
        let width = |n: i64| if n >= 10 { 2.0 } else { 1.0 } * NUMERAL_ADVANCE * NUMERAL_CAP;
        for step in [1, 2, 5, 10] {
            let mut prev: Option<(i64, f32)> = None;
            let mut clear = true;
            for n in (first..=last).filter(|n| n % step == 0) {
                let Some(x) = self.numeral_at(n, idle, max) else {
                    continue;
                };
                if let Some((m, px)) = prev {
                    if (x - px).abs() < (width(n) + width(m)) * 0.5 + NUMERAL_GAP {
                        clear = false;
                        break;
                    }
                }
                prev = Some((n, x));
            }
            if clear {
                return step;
            }
        }
        10
    }
}

/// The faces this cluster sets (a user display font replaces the numerals).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    numeral: FontId,
    label: FontId,
    wide: FontId,
    role_display: FontId,
}

/// The blade's 15 pod lights: `common::ShiftLights` split (car-aware revs), a steady shift lamp
/// from the shift point; on the limiter red and steady, with a white core flashing in the pod over
/// the gear ([`LimiterLamps`]).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Strip {
    lights: ShiftLights,
    limiter: LimiterLamps,
}

impl Strip {
    fn new() -> Self {
        Self {
            lights: ShiftLights::new(PODS as u32),
            limiter: LimiterLamps::with_red(LIMITER_RED),
        }
    }

    fn update(&mut self, sig: &Signals, palette: &Palette, hyst: f32, dt: f32, style: impl Into<LimiterStyle>) {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        self.lights
            .update_split(sig, sig.on_limiter, hyst, palette, 0.0, dt, LimiterStyle::Steady);
        self.limiter.update(sig, dt, style);
    }

    fn animating(&self) -> bool {
        self.lights.animating() || self.limiter.held()
    }

    /// The steady light under pod `i`: the build-up's stages, the shift lamp from the shift point,
    /// red on the limiter; `None` under the pod whose core flashes there.
    fn light(&self, i: usize, pal: &Palette) -> Option<Color> {
        match self.limiter.red(pal) {
            Some(_) if i == CORE_POD => None,
            Some(red) => Some(red),
            None => self.lights.color_of(i, pal),
        }
    }
}

/// `ink` dimmed so it shows at no more than [`STATIC_LUMA`] on black through `transmission`.
/// It scales the light and keeps the coverage (the overlay blends coverage in encoded space).
fn static_ink(ink: Color, transmission: f32) -> Color {
    let seen = ink.luminance() * ink.a.clamp(0.0, 1.0) * transmission.clamp(0.05, 1.0);
    if seen > STATIC_LUMA {
        ink.intensity(STATIC_LUMA / seen)
    } else {
        ink
    }
}

/// `held` moved just far enough that `raw` lies within half of `band` of it.
fn backlash(held: f32, raw: f32, band: f32) -> f32 {
    if raw.is_finite() {
        held.clamp(raw - band * 0.5, raw + band * 0.5)
    } else {
        held
    }
}

/// `g` as a share of [`G_LIMIT`] (−1..=1); not a number reads 0.
fn felt(g: f32) -> f32 {
    if g.is_finite() {
        (g / G_LIMIT).clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

/// Yaw rate (rad/s) derived from lateral G over speed, as a steady turn has it (`a = v ω`). The
/// game's own angular velocity is not verified in the golden packets.
fn derived_yaw(g_lat: f32, speed_ms: f32) -> f32 {
    if !g_lat.is_finite() || !speed_ms.is_finite() || speed_ms < YAW_MIN_SPEED {
        return 0.0;
    }
    g_lat * G0 / speed_ms
}

/// The top of the rev scale: the car's own limiter (`Signals::limiter_rpm`, car-aware revs), or
/// `EngineMaxRpm` when none is known.
fn rev_top(sig: &Signals) -> f32 {
    if sig.limiter_rpm >= 1.0 {
        sig.limiter_rpm
    } else {
        sig.max_rpm
    }
}

/// Where `rpm` sits between idle (0) and the limiter (1).
fn rev_fraction(sig: &Signals, rpm: f32) -> f32 {
    let span = (rev_top(sig) - sig.idle_rpm).max(1.0);
    let f = (rpm - sig.idle_rpm) / span;
    if f.is_finite() {
        f.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Loads this cluster's environment (`cabin_env.png`), or the family's studio without it.
fn load_environment(setup: &mut Setup<'_>) -> Option<ImageId> {
    let own = setup
        .assets
        .map(|a| a.join("clusters").join("vision_spatial_glass").join("cabin_env.png"));
    if let Some(path) = own.filter(|p| p.is_file()) {
        match setup.images.load_file(setup.device, setup.queue, &path, None) {
            Ok(image) => return Some(image),
            Err(error) => tracing::warn!(%error, "the Vision Spatial Glass cabin did not load"),
        }
    }
    liquid_glass::load_studio(setup)
}

/// One glass piece's outline as a tapered capsule (the wings).
fn tapered(a: Vec2, b: Vec2, radius_a: f32, radius_b: f32) -> Piece {
    Piece::new(Outline::Capsule {
        a,
        b,
        radius_a,
        radius_b,
    })
}

/// A light that shows the revs: an rpm through a [`REV_BAND`] backlash, then its share of the rev
/// scale on the tokens' ribbon spring.
#[derive(Debug, Clone, Copy)]
struct RevLight {
    rpm: f32,
    target: f32,
    spring: Spring,
}

impl RevLight {
    fn new(spring: Spring) -> Self {
        Self {
            rpm: 0.0,
            target: 0.0,
            spring,
        }
    }

    /// Follows `rpm` on the scale of `sig`; `resume` takes it as it is.
    fn update(&mut self, sig: &Signals, rpm: f32, resume: bool, dt: f32) {
        let was = self.rpm;
        self.rpm = if resume && rpm.is_finite() {
            rpm
        } else {
            backlash(self.rpm, rpm, REV_BAND)
        };
        self.target = rev_fraction(sig, self.rpm);
        let span = (rev_top(sig) - sig.idle_rpm).max(1.0);
        let rate = if self.rpm == was { 0.0 } else { sig.rpm_rate };
        self.spring.update_tracking(self.target, rate / span, dt);
        if resume {
            self.spring.reset(self.target);
        }
    }

    /// The lit share: idle (0) to the limiter (1).
    fn fill(&self) -> f32 {
        self.spring.value().clamp(0.0, 1.0)
    }
}

/// The Vision Spatial Glass cluster.
#[derive(Debug, Clone)]
pub struct VisionSpatialGlass {
    faces: Faces,
    sig: Signals,
    palette: Palette,
    glass: OpticalGlass,
    clear: OpticalGlass,
    light: VirtualLight,
    lean: [Spring; 2],
    lean_target: [f32; 2],
    /// Felt lateral force (share of `G_LIMIT`) on the parallax spring.
    shear: Spring,
    shear_target: f32,
    /// Felt force on the puck: x lateral, y longitudinal (share of `G_LIMIT`).
    bead: [Spring; 2],
    bead_target: [f32; 2],
    /// Wing toe from the derived yaw rate (−1..=1).
    toe: Smoothed<f32>,
    halo: Smoothed<f32>,
    /// Phase of the speed streaks along the rails (0..1).
    flow: f32,
    /// How far the clouds have drifted (px, wrapped).
    cloud_px: f32,
    /// Throttle and brake on the floor glow, smoothed so a stab never pops it.
    floor_throttle: Smoothed<f32>,
    floor_brake: Smoothed<f32>,
    /// The wings' ribbons and their balls: the revs as they are.
    rev: RevLight,
    /// The tunnel, its light round the gear and the lit numerals: they stay at the peak of an
    /// engine's bounce off its limiter (`Signals::light_rpm`).
    tunnel: RevLight,
    gear: HeroGear,
    speed: TabularSpeed,
    strip: Strip,
    /// The shift light's release under the shift point (tokens `revStages.hysteresisRpm`).
    hyst: f32,
    cue: LimiterCue,
    hop: Tween,
    /// The gear-change warp down the tunnel.
    warp: Tween,
    recede: Tween,
    show: Tween,
    /// Where the Z-hop was before this frame (s; −1 before it starts), for `glint`.
    hop_prev: f32,
    /// True while the toe, halo, floor glow or rim light still eased this frame.
    soft_moving: bool,
    /// The faces found at start-up, used again when the user's font goes back to the default.
    own_faces: Faces,
    fresh: bool,
    logo: Logo,
    environment: Option<ImageId>,
    calm: bool,
}

impl VisionSpatialGlass {
    /// Builds the cluster: faces, springs and the cabin environment (the family's studio, or the
    /// kit's analytic studio, when it is missing).
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let environment = load_environment(setup);
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "liquidGlass");
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            // TJX, 2026-12-22: "Way better font". One round family for the whole dash.
            gear: setup.fonts.find("Outfit", 600, false).unwrap_or(display),
            speed: setup.fonts.find("Outfit", 500, false).unwrap_or(display),
            numeral: setup.fonts.find("Outfit", 500, false).unwrap_or(display),
            label: setup.fonts.find("Outfit", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        let mut show = Tween::new(t.durations.materialize);
        show.restart();
        let parallax = SpringSpec::critical(SHEAR_PERIOD);
        Self {
            faces,
            sig: Signals::default(),
            palette,
            glass: t.optical_glass(&palette),
            clear: t.optical_glass(&palette),
            light: VirtualLight::new(t),
            lean: [Spring::new(t.springs.light, 0.0), Spring::new(t.springs.light, 0.0)],
            lean_target: [0.0; 2],
            shear: Spring::new(parallax, 0.0),
            shear_target: 0.0,
            bead: [Spring::new(t.springs.g_ball, 0.0), Spring::new(t.springs.g_ball, 0.0)],
            bead_target: [0.0; 2],
            toe: Smoothed::new(0.0, 0.25),
            halo: Smoothed::new(0.0, 0.12),
            flow: 0.0,
            cloud_px: 0.0,
            floor_throttle: Smoothed::new(0.0, 0.15),
            floor_brake: Smoothed::new(0.0, 0.08),
            rev: RevLight::new(Spring::new(t.springs.ribbon, 0.0)),
            tunnel: RevLight::new(Spring::new(t.springs.ribbon, 0.0)),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            strip: Strip::new(),
            hyst: t.rev_stages.hysteresis_rpm,
            cue: LimiterCue::new(),
            hop: Tween::new(HOP_S),
            warp: Tween::new(WARP_S),
            recede: Tween::new(RECEDE_S),
            show,
            hop_prev: -1.0,
            soft_moving: false,
            own_faces: faces,
            fresh: true,
            logo: Logo::default(),
            environment,
            calm: false,
        }
    }

    /// How far piece `depth` (0 wings, 1 pane, 2 puck, 3 blade) has materialised: back to front,
    /// each over most of the show and a little after the one behind it.
    fn shown(&self, depth: usize) -> f32 {
        let lag = 0.15 * depth as f32;
        let k = ((self.show.progress() - lag) / (1.0 - 0.45)).clamp(0.0, 1.0);
        if !self.show.running() {
            return 1.0;
        }
        let k = 1.0 - k;
        1.0 - k * k * k
    }

    /// Lateral offset of depth `depth` (index into `SHEAR`), or of the tunnel and sky (`None`).
    fn shear_px(&self, depth: Option<usize>) -> f32 {
        let k = depth.map_or(BACK_SHEAR, |d| SHEAR[d]);
        self.shear.value() * G_LIMIT * k
    }

    /// The eased values `animating` watches besides the springs: the wing toe, the slip halo,
    /// the floor glow's throttle and brake, and the rim light's angle.
    fn soft_values(&self) -> [f32; 5] {
        [
            self.toe.value(),
            self.halo.value(),
            self.floor_throttle.value(),
            self.floor_brake.value(),
            self.light.angle(),
        ]
    }

    /// The glint level on depth `layer` (0 wings, 1 pane, 2 blade) during the Z-hop: lit while
    /// the hop is inside the layer's window, and on the frame that crosses the window's start,
    /// so a long frame (below 50 fps) never skips a layer.
    fn glint(&self, layer: usize) -> f32 {
        if !self.hop.running() {
            return 0.0;
        }
        let start = HOP_STEP * layer as f32;
        let now = self.hop.progress() * HOP_S;
        let crossed = self.hop_prev < start && start <= now;
        if crossed || (start..start + GLINT_S).contains(&now) {
            GLINT_LEVEL
        } else {
            0.0
        }
    }

    /// How far the pane has receded (px).
    fn receded(&self) -> f32 {
        if self.recede.running() {
            RECEDE_PX * (PI * self.recede.progress()).sin()
        } else {
            0.0
        }
    }

    /// The pane this frame: sheared, and inset while it recedes.
    fn pane(&self, g: &Geom) -> Rect {
        g.pane
            .translate(vec2(self.shear_px(Some(1)), 0.0))
            .inset(self.receded())
    }

    /// The left (`sign` −1) or right (`sign` 1) wing's glass piece this frame.
    fn wing(&self, g: &Geom, sign: f32) -> Piece {
        // Toe-in follows the yaw: turning right swings the right wing further in.
        let toe = self.toe.value().clamp(-1.0, 1.0) * TOE_DEG * TOE_PX_PER_DEG * sign;
        let dx = self.shear_px(Some(0));
        let mirror = |v: Vec2| vec2(v.x * -sign + dx, v.y);
        tapered(
            mirror(g.wing_inner),
            mirror(g.wing_outer),
            g.wing_inner_r,
            (g.wing_outer_r + toe).max(g.wing_inner_r),
        )
        .section(WING_THICK, 30.0, 8.0)
    }
}

impl Cluster for VisionSpatialGlass {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let sig = *input.signals;
        // Back after a gap (the host skips `update` while the dash is hidden for a menu, a pause
        // or the OSD), or across a race edge: take the car as it is, as on the first frame, so a
        // gear changed while hidden does not replay the upshift hop and warp.
        let resume = resumes(self.fresh, self.sig.race_on, sig.race_on, input.dt);
        if sig.race_on && !self.sig.race_on && !self.show.running() {
            self.show.restart();
        }
        self.sig = sig;
        self.palette = *input.palette;
        self.calm = input.reduced_flash;
        self.rev.update(&sig, sig.rpm, resume, dt);
        self.tunnel.update(&sig, sig.light_rpm(), resume, dt);
        // A user font replaces the numerals; going back to the default brings back this dash's
        // own faces, not the role's display font.
        let display = input.fonts.display;
        if display != self.faces.role_display {
            self.faces = if display == self.own_faces.role_display {
                self.own_faces
            } else {
                Faces {
                    gear: display,
                    speed: display,
                    numeral: display,
                    role_display: display,
                    ..self.own_faces
                }
            };
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
        self.strip
            .update(&sig, &self.palette, self.hyst, dt, input.limiter_style);
        // The limiter heat warms on the limiter itself, never on time past the shift (RL7). The
        // colours do not wait for it: they turn with the strip, on the same frame (RL2).
        self.cue.update_on_limiter(&sig, 0.25, dt);
        if resume {
            self.gear.snap(sig.gear);
            self.fresh = false;
        }
        // Steady on the limiter in every style: the flash is the strip's (RL20).
        self.gear.update(sig.gear, 0.0, dt);
        let hop_starts = self.gear.since_change() == 0.0 && self.gear.was_upshift() && !self.calm;
        if hop_starts {
            self.hop.restart();
            self.warp.restart();
            self.recede.restart();
        }
        // Where the hop was before this frame's step (`glint`); before its start on the frame it
        // starts, so the wings' glint shows whatever the frame time.
        self.hop_prev = if hop_starts || !self.hop.running() {
            -1.0
        } else {
            self.hop.progress() * HOP_S
        };
        self.hop.update(dt);
        self.warp.update(dt);
        self.recede.update(dt);
        self.show.update(dt);
        self.speed.update(sig.speed);

        // Felt force: accelerating right pushes the stack left.
        self.shear_target = -felt(sig.g_lat);
        self.shear.update(self.shear_target, dt);
        self.bead_target = [-felt(sig.g_lat), felt(sig.g_long)];
        for (s, t) in self.bead.iter_mut().zip(self.bead_target) {
            s.update(t, dt);
        }
        let soft_before = self.soft_values();
        self.toe
            .update((derived_yaw(sig.g_lat, sig.speed_ms) / YAW_FULL).clamp(-1.0, 1.0), dt);
        let slip = if sig.slip_deg.is_finite() {
            ((sig.slip_deg.abs() - 3.0) / 15.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.halo.update(slip * slip * (3.0 - 2.0 * slip), dt);
        let unit = |x: f32| if x.is_finite() { x.clamp(0.0, 1.0) } else { 0.0 };
        self.floor_throttle.update(unit(sig.throttle), dt);
        self.floor_brake.update(unit(sig.brake), dt);
        let speed = if sig.speed_ms.is_finite() {
            sig.speed_ms.max(0.0)
        } else {
            0.0
        };
        // In reverse the world runs back into the tunnel; paused (race off), it holds still.
        let dir = if sig.gear == Gear::Reverse { -1.0 } else { 1.0 };
        // Reduced flash (`calm`) holds the streaks and the clouds still.
        if speed >= STREAK_MIN_SPEED && sig.race_on && !self.calm {
            self.flow = (self.flow + dir * speed * STREAK_RATE * dt).rem_euclid(1.0);
            self.cloud_px = (self.cloud_px + dir * speed * CLOUD_DRIFT * dt).rem_euclid(1.0e4);
        }

        // One light on every rim: lateral G swings it, acceleration leans it.
        let op = &input.tokens.optics;
        self.light.update(sig.g_lat, dt);
        // Still easing (`animating`): a step this frame larger than one that no pixel shows.
        self.soft_moving = self
            .soft_values()
            .iter()
            .zip(soft_before)
            .any(|(a, b)| (a - b).abs() > SOFT_EPS);
        self.lean_target = [
            felt(sig.g_long) * G_LIMIT * op.tilt_per_g,
            felt(sig.g_lat) * G_LIMIT * op.tilt_per_g,
        ];
        for (s, t) in self.lean.iter_mut().zip(self.lean_target) {
            s.update(t, dt);
        }
        let mut glass = studio_glass(
            input.tokens.optical_glass(&self.palette),
            self.environment,
            self.palette.primary,
        );
        aim_studio(
            &mut glass,
            self.light.angle(),
            op.key_elevation,
            vec2(self.lean[0].value(), self.lean[1].value()),
        );
        self.glass = glass;
        self.clear = glass;
        self.clear.absorption = [absorption_coefficient(op.clarity, op.tint_depth); 3];
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = &COCKPIT;
        let pal = self.palette;
        let heat = self.cue.level();
        self.draw_sky(p, g, &pal, heat);
        self.draw_tunnel(p, g, &pal, heat);
        self.draw_rails(p, g, &pal);
        self.draw_cores(p, g, &pal);
        self.draw_pane_lights(p, g, &pal, heat);
        self.draw_puck(p, g, &pal);
        self.draw_ribbons(p, g, &pal, heat);
        self.draw_pods(p, g, &pal);
        self.draw_glass(p, g);
        self.draw_limiter_core(p, g, &pal);
        self.draw_wing_text(p, g, &pal);
        self.draw_rims(p, g, &pal, heat);
    }

    fn animating(&self) -> bool {
        self.show.running()
            || (self.sig.speed_ms >= STREAK_MIN_SPEED && !self.calm)
            || self.hop.running()
            || self.warp.running()
            || self.recede.running()
            || self.strip.animating()
            || self.gear.animating()
            || self.cue.animating()
            || [&self.rev, &self.tunnel]
                .iter()
                .any(|l| !l.spring.settled(l.target, 0.001))
            || !self.shear.settled(self.shear_target, 0.002)
            || !self.lean[0].settled(self.lean_target[0], 0.001)
            || !self.lean[1].settled(self.lean_target[1], 0.001)
            || !self.bead[0].settled(self.bead_target[0], 0.002)
            || !self.bead[1].settled(self.bead_target[1], 0.002)
            || self.soft_moving
    }
}

impl VisionSpatialGlass {
    /// The dim visionOS sky: a floor glow under the horizon and soft clouds over it, all tilted
    /// by felt lateral G about the vanishing point, then the horizon line itself.
    fn draw_sky(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, heat: f32) {
        let roles = pal.roles;
        let v = g.vanish + vec2(self.shear_px(None), 0.0);
        let tilt = deg(self.shear.value() * G_LIMIT * HORIZON_TILT);
        let env = g.envelope;
        // Throttle lifts the floor glow; the brake warms it towards the warning red. On the limiter
        // it goes out, so no navy field sits beside the pane while the tunnel holds its colour.
        let floor = pal
            .primary
            .lerp(roles.warning, FLOOR_BRAKE * self.floor_brake.value())
            .intensity((0.6 + FLOOR_THROTTLE * self.floor_throttle.value()) * (1.0 - heat));
        p.scoped(|p| {
            // The sky never leaves the envelope, whatever the tilt or the drift.
            p.clip(env, 0.0);
            p.transform(&Affine::rotate_about(tilt, v));
            // The floor glow: brightest at the horizon under the vanishing point, fading out
            // sideways and down (a radial gradient squashed to the floor's perspective).
            let squash = FLOOR_SQUASH;
            let reach = env.max.x * FLOOR_REACH;
            p.scoped(|p| {
                p.transform(
                    &Affine::translate(-v)
                        .then(&Affine::scale_xy(1.0, squash))
                        .then(&Affine::translate(v)),
                );
                p.fill(
                    &Shape::rect(Rect {
                        min: vec2(v.x - reach, v.y),
                        // Only as deep as the gradient reaches (its radius), so no fill is spent past its end.
                        max: vec2(v.x + reach, v.y + reach.min((env.max.y - v.y) / squash)),
                    }),
                    // The sky is light, not a surface: `fade` lowers its coverage with its light,
                    // so over the game it adds a glow instead of laying a dark band.
                    // Dark under the pane and brightest just beyond its sides (its half width is
                    // 0.54 of the reach): under the pane the floor's top edge showed through the
                    // black core as a seam across the gear (the cold reviewer's finding, 29 Nov).
                    Gradient::radial(v, reach)
                        .stop(0.0, floor.with_alpha(0.0))
                        .stop(0.42, floor.with_alpha(0.0))
                        .stop(0.62, floor.fade(SKY_LEVEL * 1.6))
                        .stop(0.8, floor.fade(SKY_LEVEL * 0.5))
                        .stop(1.0, floor.with_alpha(0.0)),
                );
            });
            // Dusk stratus: long thin streaks of cloud above the horizon, drifting slowly with the
            // car's speed (far away, so a fraction of a pixel per metre).
            let cloud = roles.ink.lerp(pal.primary, 0.45);
            for (i, &(x, y, half, k)) in CLOUDS.iter().enumerate() {
                let span = env.width() + 2.0 * CLOUD_WRAP;
                let drift = (x - self.cloud_px * (0.6 + 0.2 * i as f32) - env.min.x + CLOUD_WRAP).rem_euclid(span);
                let cx = env.min.x - CLOUD_WRAP + drift;
                // Near the envelope's ends a streak shrinks and dims to fit inside, so its light
                // ends before the clip: no hard edge, and no pop as it wraps.
                let half = half.min(env.max.x - cx.abs() - CLOUD_MARGIN);
                if half <= 1.0 {
                    continue;
                }
                let edge = half / CLOUDS[i].2;
                let at = vec2(cx, v.y + y);
                p.scoped(|p| {
                    p.transform(
                        &Affine::translate(-at)
                            .then(&Affine::scale_xy(1.0, CLOUD_FLAT))
                            .then(&Affine::translate(at)),
                    );
                    p.fill(
                        &Shape::circle(at, half),
                        Gradient::radial(at, half)
                            .stop(0.0, cloud.fade(SKY_LEVEL * k * edge))
                            .stop(0.45, cloud.fade(SKY_LEVEL * 0.4 * k * edge))
                            .stop(1.0, cloud.with_alpha(0.0)),
                    );
                });
            }
            let line = roles.ink.lerp(pal.primary, 0.5);
            // The horizon line runs out either side of the pane and fades before it, so it never
            // crosses the gear as a seam in the glass (the cold reviewer's finding, 29 Nov).
            let half = self.pane(g).width() * 0.5 + HORIZON_GAP;
            for (a, b) in [(env.min.x, v.x - half), (env.max.x, v.x + half)] {
                if (b - a).abs() < 1.0 {
                    continue;
                }
                p.fill(
                    &Shape::line(vec2(a, v.y), vec2(b, v.y), 2.0),
                    Gradient::linear(vec2(a, v.y), vec2(b, v.y))
                        .stop(0.0, line.with_alpha(0.0))
                        .stop(0.6, line.fade(0.18))
                        .stop(1.0, line.with_alpha(0.0)),
                );
            }
        });
    }

    /// Where the shift colour starts on the rev scale (0..=1); past its end with no gear to shift to,
    /// where nothing says shift (RL17).
    fn shift_share(&self) -> f32 {
        if self.sig.no_shift_cue {
            f32::INFINITY
        } else {
            rev_fraction(&self.sig, self.sig.shift_rpm)
        }
    }

    /// Rank 3: the rev tunnel. Ring `i` lights once the rpm passes `(i + 1) / RINGS` of the span,
    /// back to front; the ring being reached fades in. Lit rings lean from the primary colour to
    /// a pale sky blue towards the driver, rings past the shift point take the shift colour, and
    /// on the limiter the whole lit tunnel holds the strip's red.
    fn draw_tunnel(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, heat: f32) {
        let roles = pal.roles;
        let v = g.vanish + vec2(self.shear_px(None), 0.0);
        let fill = self.tunnel.fill() * RINGS as f32;
        let shift_at = self.shift_share() * RINGS as f32;
        let near = pal.secondary;
        let mut lit: [Option<Color>; RINGS] = [None; RINGS];
        for (i, slot) in lit.iter_mut().enumerate() {
            let on = (fill - i as f32).clamp(0.0, 1.0);
            if on <= 0.0 {
                continue;
            }
            let depth = i as f32 / (RINGS - 1) as f32;
            let hue = if (i as f32 + 1.0) > shift_at + 1e-3 {
                pal.shift
            } else {
                pal.primary.lerp(near, depth)
            };
            *slot = Some(
                self.limiter_hue(hue, pal)
                    .intensity(TUNNEL_LEVEL * on * fog(i) * (1.0 - LIMITER_TUNNEL_DIM * heat)),
            );
        }
        // Unlit rings: a node of light at each corner, on the rails; the tunnel reads as a calm
        // lattice until the rpm lights it.
        let corner = g.rail_corner();
        for (i, _) in lit.iter().enumerate().filter(|(_, c)| c.is_none()) {
            let depth = i as f32 / (RINGS - 1) as f32;
            let s = Geom::ring_scale(i as f32);
            let r = NODE_R.0 + (NODE_R.1 - NODE_R.0) * depth;
            let color = roles
                .ink
                .intensity(NODE_LEVEL.0 + (NODE_LEVEL.1 - NODE_LEVEL.0) * depth);
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                p.fill(&Shape::circle(v + vec2(corner.x * sx, corner.y * sy) * s, r), color);
            }
        }
        let head = lit.iter().rposition(Option::is_some);
        // Tubes of light (board v3): the ring, then a thin hot core on the nearest rings. The glow
        // is the bloom's alone: the drawn halo under the outer rings went for the GPU budget.
        // Each lit ring, then the warp: in the bloom layer where its glow stays inside the
        // envelope, plain where it does not.
        let warp = self.warp.running().then(|| {
            let k = self.warp.progress();
            // It starts at the first ring whose top and bottom sides clear the pane, so it never
            // crosses the gear while the new numeral settles.
            let pane = self.pane(g);
            let clear = (pane.max.y - v.y).max(v.y - pane.min.y);
            let first = (0..RINGS).find(|&i| g.ring(i as f32).0.y >= clear).unwrap_or(RINGS - 1) as f32;
            let u = first + k * k * ((RINGS - 1) as f32 - first);
            let color = roles.ink.lerp(pal.primary, 0.25).intensity(WARP_LEVEL * (1.0 - k));
            (u, color, WARP_WIDEN * k)
        });
        let strokes = |p: &mut Painter<'_>, bloomed: bool| {
            for (i, color) in lit.iter().enumerate() {
                // Lit rings behind the pane are drawn too: they glow through its core.
                let Some(c) = color else { continue };
                let u = i as f32;
                if g.ring_blooms(u) != bloomed {
                    continue;
                }
                if Some(i) == head {
                    let on = (fill - u).clamp(0.0, 1.0);
                    let full = c.intensity(HEAD_LEVEL / (TUNNEL_LEVEL * on * fog(i)).max(1e-3));
                    // On the limiter the head holds the tunnel's steady colour, neither whiter
                    // nor wider, so the blade's white core stays the brightest thing (rank 1).
                    let white = HEAD_WHITE * (1.0 - heat);
                    let widen = HEAD_WIDEN * (1.0 - heat);
                    ring(p, g, v, u, full.lerp(roles.ink, white).fade(on), widen);
                } else {
                    ring(p, g, v, u, *c, 0.0);
                }
            }
            // The gear change: a ring of white light rushes from the vanishing point to the
            // driver, the whole tunnel in one stroke.
            if let Some((u, color, widen)) = warp {
                if g.ring_blooms(u) == bloomed {
                    ring(p, g, v, u, color, widen);
                }
            }
        };
        // The streaks share the tunnel's bloom layer: one layer pass, not two.
        p.layer(LayerOptions::bloom(), |p| {
            strokes(p, true);
            self.draw_streak_lights(p, g, pal);
        });
        strokes(p, false);
        // Thin hot cores on the nearest rings, without bloom.
        for (i, _) in lit.iter().enumerate().filter(|(_, c)| c.is_some()) {
            let depth = i as f32 / (RINGS - 1) as f32;
            if depth > CORE_FROM {
                let core = roles.ink.intensity(
                    RING_CORE_LEVEL * (depth - CORE_FROM) / (1.0 - CORE_FROM) * (1.0 - LIMITER_CORE_DIM * heat),
                );
                ring(p, g, v, i as f32, core, 1.2 - Geom::ring_stroke(i));
            }
        }
    }

    /// A point on the corner rail `(sx, sy)` at depth `u` (0 the vanishing point, 1 the nearest
    /// ring's corner).
    fn rail_at(&self, g: &Geom, u: f32, sx: f32, sy: f32) -> Vec2 {
        let v = g.vanish + vec2(self.shear_px(None), 0.0);
        let corner = g.rail_corner();
        v + vec2(corner.x * sx, corner.y * sy) * Geom::ring_scale(u * (RINGS - 1) as f32)
    }

    /// The tunnel's four corner rails, from the vanishing point to the nearest ring's corners.
    fn draw_rails(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        for (sx, sy) in RAIL_QUADS {
            p.fill(
                &Shape::line(self.rail_at(g, 0.0, sx, sy), self.rail_at(g, 1.0, sx, sy), 1.5),
                pal.roles.ink.intensity(RAIL_IDLE),
            );
        }
    }

    /// Light streaks running along the rails towards the driver at the car's speed (inside the
    /// tunnel's bloom layer). Each streak brightens and lengthens as it nears, as a light passing a
    /// camera does. Reduced flash (`calm`) leaves them out: on the rails they flicker at 12–15 Hz.
    fn draw_streak_lights(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        if self.calm || self.sig.speed_ms < STREAK_MIN_SPEED || !self.sig.speed_ms.is_finite() {
            return;
        }
        let near = pal.secondary;
        for k in 0..STREAKS {
            let u = (self.flow + k as f32 / STREAKS as f32).rem_euclid(1.0);
            let tail = (u - STREAK_LEN).max(0.0);
            // Fade in from the vanishing point and out at the near end, so no streak pops.
            let level = STREAK_LEVEL * (u / 0.25).min(1.0) * ((1.0 - u) / 0.12).min(1.0);
            if level <= 0.005 || u - tail < 1e-3 {
                continue;
            }
            let color = pal.primary.lerp(near, u).intensity(level);
            for (sx, sy) in RAIL_QUADS {
                p.fill(
                    &Shape::line(self.rail_at(g, tail, sx, sy), self.rail_at(g, u, sx, sy), 1.5 + 2.5 * u),
                    color,
                );
            }
        }
    }

    /// Black cores under the pane and the puck, soft at the rim, so the numerals and the bead
    /// keep their contrast over the tunnel and the cabin.
    fn draw_cores(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let black = pal.roles.oled_black.with_alpha(CORE_ALPHA);
        let soft = Glow {
            sigma: 6.0,
            intensity: 1.0,
            fill_inside: true,
        };
        let core = self.pane(g).inset(g.core_inset);
        p.glow(
            &Shape::round_rect(core, (g.pane_radius - g.core_inset).max(1.0)),
            black,
            soft,
        );
        let puck = g.puck + vec2(self.shear_px(Some(2)), 0.0);
        p.glow(&Shape::circle(puck, g.puck_r - 10.0), black, soft);
        // The blade and the wings' rpm ribbons float over the tunnel's outer rings, which take
        // the same shift colour on the limiter: a core under each keeps the lit pods and the
        // ribbon apart from the rings behind them (3:1 for a graphic).
        let blade = g.blade.translate(vec2(self.shear_px(Some(3)), 0.0));
        p.glow(&Shape::round_rect(blade, blade.height() * 0.5), black, soft);
        let dx = self.shear_px(Some(0));
        for sign in [-1.0_f32, 1.0] {
            let (x0, x1) = (g.ribbon_in * -sign + dx, g.ribbon_out * -sign + dx);
            let track = Rect {
                min: vec2(x0.min(x1) - RIBBON_CORE.0, g.ribbon_y - RIBBON_CORE.1),
                max: vec2(x0.max(x1) + RIBBON_CORE.0, g.ribbon_y + RIBBON_CORE.1),
            };
            p.glow(&Shape::round_rect(track, RIBBON_CORE.1), black, soft);
        }
    }

    /// Rank 1 and 2 on the untilted pane: the speed above the gear. The gear blooms softly only
    /// on the limiter.
    fn draw_pane_lights(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, heat: f32) {
        let dx = self.shear_px(Some(1));
        let gear_at = vec2(dx, g.gear_baseline - g.gear_cap * 0.5);
        // The gear sits in the tunnel's light (board v3): a wide faint glow in the colour of the
        // lit tunnel, under the white numeral.
        let fill = self.tunnel.fill();
        if fill > 0.01 {
            let near = pal.secondary;
            let tint = self.limiter_hue(pal.primary.lerp(near, fill), pal);
            let r = g.gear_cap * GEAR_GLOW_R;
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                p.fill(
                    &Shape::circle(gear_at, r),
                    Gradient::radial(gear_at, r)
                        .stop(0.0, tint.intensity(GEAR_GLOW * fill.sqrt()))
                        .stop(1.0, tint.with_alpha(0.0)),
                );
            });
        }
        // The gear stays inside the pane's core and above the puck, which overlaps the core's lower
        // edge and whose lens would magnify whatever reached under it.
        let mut core = self.pane(g).inset(g.core_inset);
        core.max.y = core.max.y.min(g.puck.y - g.puck_r - GEAR_CLIP_GAP);
        p.scoped(|p| {
            p.clip(core, (g.pane_radius - g.core_inset).max(0.0));
            self.gear.draw(p, gear_at, self.faces.gear, g.gear_cap, pal);
            if heat > 0.01 {
                p.layer(LayerOptions::bloom(), |p| {
                    let c = self.gear.color(pal).fade(0.35 * heat);
                    self.gear.draw_with(p, gear_at, self.faces.gear, g.gear_cap, c);
                });
            }
        });
        let speed_at = vec2(dx, g.speed_baseline - g.speed_cap * 0.5);
        let digits = TextStyle::new(self.faces.speed, g.speed_cap)
            .paint(pal.roles.ink)
            .align(Align::Right, VAlign::CapMiddle)
            .set_figures();
        // One figure on the gear's axis, and its unit on the same baseline just right of it, in
        // the static ink. The last digit and the unit move only when the speed gains or loses a
        // digit.
        let speed = self.speed.value();
        let right = speed_at.x + p.fonts().set_room(speed, &digits) * 0.5;
        p.number(vec2(right, speed_at.y), speed, 3, &digits, None);
        let unit = TextStyle::new(self.faces.label, LABEL_CAP)
            .paint(static_ink(pal.roles.ink, 1.0))
            .align(Align::Left, VAlign::Baseline);
        p.text(vec2(right + 16.0, g.speed_baseline), self.sig.unit.label_lower(), &unit);
    }

    /// Rank 4 under the puck: a tilted reference ring (felt G tilts the puck as a gimbal), the
    /// bead where the force is felt with its halo spreading as the body slips, and three caution
    /// arcs round the rim that step on with the brake.
    fn draw_puck(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let c = g.puck + vec2(self.shear_px(Some(2)), 0.0);
        let (bx, by) = (self.bead[0].value(), self.bead[1].value());
        // The gimbal: rolled by lateral force, foreshortened by longitudinal force.
        let roll = deg(-bx * 12.0);
        let squash = 1.0 - 0.35 * by.abs();
        p.scoped(|p| {
            p.transform(
                &Affine::translate(-c)
                    .then(&Affine::scale_xy(1.0, squash))
                    .then(&Affine::rotate(roll))
                    .then(&Affine::translate(c)),
            );
            p.stroke(
                &Shape::circle(c, g.puck_r * 0.62),
                roles.ink.intensity(0.22),
                Stroke::new(2.0),
            );
            p.fill(
                &Shape::line(c - vec2(g.puck_r * 0.62, 0.0), c + vec2(g.puck_r * 0.62, 0.0), 1.5),
                roles.ink.intensity(0.16),
            );
        });
        let mut reach = vec2(bx, by) * (G_LIMIT * BEAD_PER_G);
        let len = reach.length();
        if len > BEAD_REACH {
            reach = reach * (BEAD_REACH / len);
        }
        let at = c + reach;
        let d = self.halo.value().clamp(0.0, 1.0);
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            let r = g.puck_r * 0.36;
            p.fill(
                &Shape::circle(at, r),
                Gradient::radial(at, r)
                    .stop(0.0, roles.ink.with_alpha(0.95 * (1.0 - 0.6 * d)))
                    .stop(0.3, roles.ink.with_alpha(0.6 * (1.0 - 0.6 * d)))
                    .stop(0.6, pal.primary.with_alpha(0.4))
                    .stop(1.0, pal.primary.with_alpha(0.0)),
            );
            if d > 0.01 {
                let ring_r = g.puck_r * (0.18 + 0.12 * d);
                p.fill(
                    &Shape::ring(at, ring_r, (ring_r * 0.3).max(1.0)),
                    Gradient::radial(at, ring_r * 1.2)
                        .stop(0.6, pal.primary.with_alpha(0.0))
                        .stop(0.83, roles.ink.with_alpha(0.7 * d))
                        .stop(1.0, pal.primary.with_alpha(0.0)),
                );
            }
        });
        let brake = if self.sig.brake.is_finite() {
            self.sig.brake.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let steps = caution_steps(brake);
        let rim = g.puck_r + 10.0;
        for k in 0..3 {
            let a = deg(50.0 + 40.0 * k as f32) - deg(14.0);
            let color = if k < steps {
                roles.caution
            } else {
                roles.ink.intensity(0.08)
            };
            p.fill(&Shape::arc(c, rim, 4.0, a, deg(28.0), Cap::Round), color);
        }
    }

    /// Rank 1: the light under each pod (`common::ShiftLights`). Unlit pods are near-black slits
    /// under the blade glass.
    fn draw_pods(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let dx = self.shear_px(Some(3));
        let lit = g.pod - Vec2::splat(6.0);
        for c in g.pod_centers() {
            let r = Rect::from_center_size(c + vec2(dx, 0.0), lit);
            p.fill(
                &Shape::round_rect(r, r.height() * 0.5),
                pal.roles.ink.intensity(POD_UNLIT),
            );
        }
        let limiter = &self.strip.limiter;
        for (i, c) in g.pod_centers().iter().enumerate() {
            let r = Rect::from_center_size(*c + vec2(dx, 0.0), lit);
            let shape = Shape::round_rect(r, r.height() * 0.5);
            match self.strip.light(i, pal) {
                Some(red) if limiter.held() => p.fill(&shape, LimiterLamps::red_lens(red, r)),
                Some(color) => p.fill(&shape, color),
                None => {}
            }
        }
    }

    /// The white core in the middle pod, on the limiter. It is drawn over the glass: under it the
    /// blade stretches the light into a hard white block.
    fn draw_limiter_core(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let at = g.pod_centers()[CORE_POD] + vec2(self.shear_px(Some(3)), 0.0);
        self.strip.limiter.draw_core(p, at, &LIMITER_CORE, pal);
    }

    /// `hue`, or the strip's red while the limiter look holds: the tunnel, the gear's glow and the
    /// rev bars turn with the strip, on the same frame, and hold through a bounce.
    fn limiter_hue(&self, hue: Color, pal: &Palette) -> Color {
        if self.strip.limiter.held() {
            pal.roles.warning.intensity(LIMITER_LINES)
        } else {
            hue
        }
    }

    /// All the glass, in one layer, back to front: the wings, the pane, the puck and the blade.
    /// Each grows in in its turn on show (its thickness, never its opacity).
    fn draw_glass(&self, p: &mut Painter<'_>, g: &Geom) {
        let with = |glass: OpticalGlass, depth: usize| OpticalGlass {
            materialize: self.shown(depth),
            ..glass
        };
        let wings = [self.wing(g, -1.0), self.wing(g, 1.0)];
        let pane = self.pane(g);
        let pane = [Piece::round_rect(pane, g.pane_radius).section(28.0, 24.0, 14.0)];
        let puck = [Piece::circle(g.puck + vec2(self.shear_px(Some(2)), 0.0), g.puck_r).dome(PUCK_THICK, 8.0)];
        let blade =
            [Piece::pill(g.blade.translate(vec2(self.shear_px(Some(3)), 0.0))).dome(g.blade.height() * 0.5, 4.0)];
        p.layer(LayerOptions::glass(0.0), |p| {
            for w in &wings {
                p.fill(
                    &Shape::Blob {
                        pieces: core::slice::from_ref(w),
                        smooth: 0.0,
                    },
                    with(self.glass, 0),
                );
            }
            p.fill(
                &Shape::Blob {
                    pieces: &pane,
                    smooth: 0.0,
                },
                with(self.clear, 1),
            );
            p.fill(
                &Shape::Blob {
                    pieces: &puck,
                    smooth: 0.0,
                },
                with(self.glass, 2),
            );
            p.fill(
                &Shape::Blob {
                    pieces: &blade,
                    smooth: 0.0,
                },
                with(self.glass, 3),
            );
        });
    }

    /// Under the wings' glass (board v5): each wing's rpm ribbon, a faint track that fills
    /// outward from the pane with the rpm, in the shift colour past the shift point, a white
    /// bead at its head. The glass over it bends it.
    fn draw_ribbons(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, heat: f32) {
        let roles = pal.roles;
        let dx = self.shear_px(Some(0));
        let near = pal.secondary;
        let fill = self.rev.fill();
        let shift_at = self.shift_share();
        let shift = self.limiter_hue(pal.shift, pal);
        // On the limiter the bars burn the whole alarm red and grow by a third: red gives little
        // light, and as thin as before they read 2.8:1 at a glance where a graphic needs 3:1.
        let held = self.strip.limiter.held();
        let (lit, late, level, h) = if held {
            (roles.warning, roles.warning, 1.0, RIBBON_LIMITER * g.ribbon_h)
        } else {
            (pal.primary.lerp(near, fill), pal.shift, RIBBON_LEVEL, g.ribbon_h)
        };
        // Left wing span from a to b (a nearer the pane); the right wing mirrors it.
        let bar = |a: f32, b: f32, sign: f32, extra: f32| {
            let (x0, x1) = (a * -sign + dx, b * -sign + dx);
            let r = Rect {
                min: vec2(x0.min(x1) - extra * 0.5, g.ribbon_y - (h + extra) * 0.5),
                max: vec2(x0.max(x1) + extra * 0.5, g.ribbon_y + (h + extra) * 0.5),
            };
            (r, r.height() * 0.5)
        };
        for sign in [-1.0, 1.0] {
            let (track, r) = bar(g.ribbon_in, g.ribbon_out, sign, 0.0);
            p.fill(&Shape::round_rect(track, r), roles.ink.intensity(TRACK_LEVEL));
            if fill <= 0.002 {
                continue;
            }
            let head = g.ribbon_x(fill);
            // One colour on the limiter, so one bar: two would show a notch at the shift point.
            let split = if held { head } else { g.ribbon_x(shift_at.min(fill)) };
            let mut segment = |a: f32, b: f32, color: Color| {
                if (b - a).abs() < 0.5 {
                    return;
                }
                let (halo, hr) = bar(a, b, sign, RIBBON_HALO.1);
                p.fill(&Shape::round_rect(halo, hr), color.intensity(RIBBON_HALO.0).fade(0.6));
                let (core, cr) = bar(a, b, sign, 0.0);
                p.fill(&Shape::round_rect(core, cr), color.intensity(level));
            };
            segment(g.ribbon_in, split, lit);
            segment(split, head, late);
            let bead = vec2(head * -sign + dx, g.ribbon_y);
            if heat > 0.01 && held {
                // The bead's warning halo on the limiter (family spec): a soft disc of the strip's
                // red round the white bead.
                let r = BEAD_R * BEAD_WARN.1;
                p.fill(
                    &Shape::circle(bead, r),
                    Gradient::radial(bead, r)
                        .stop(0.0, shift.fade(BEAD_WARN.0 * heat))
                        .stop(1.0, shift.with_alpha(0.0)),
                );
            }
            p.fill(&Shape::circle(bead, BEAD_R), roles.ink.intensity(0.95));
        }
    }

    /// Over the glass, on the wings: the numerals over the ribbons (one per 1000 rpm on a linear
    /// scale, thinned on high-revving cars, lit once the rpm passes them, red from the shift
    /// point), "RPM ×1000" on the left wing, and the car's logo (`input.logo`: the brand, or the OSD
    /// custom name for a car with no brand) on the right.
    fn draw_wing_text(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        // Drawn over the glass, so nothing dims them on the way to the eye.
        let ink = static_ink(roles.ink, 1.0);
        let red = static_ink(roles.warning, 1.0);
        let near = pal.secondary;
        let dx = self.shear_px(Some(0));
        let numeral = TextStyle::new(self.faces.numeral, NUMERAL_CAP)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular()
            .tracking(p.fonts().tabular_tight(self.faces.numeral));
        let (idle, max) = (self.sig.idle_rpm, rev_top(&self.sig));
        let (first, last) = numeral_range(idle, max);
        let step = g.numeral_step(idle, max);
        for n in (first..=last).filter(|n| n % step == 0) {
            let rpm = n as f32 * 1000.0;
            let Some(x) = g.numeral_at(n, idle, max) else { continue };
            let over_shift = rpm >= self.sig.shift_rpm;
            let paint = if self.tunnel.rpm >= rpm {
                let revs = pal.primary.lerp(near, rev_fraction(&self.sig, rpm));
                let hue = match (over_shift, self.sig.no_shift_cue) {
                    (true, false) => self.limiter_hue(pal.shift, pal),
                    (true, true) => self.limiter_hue(revs, pal),
                    (false, _) => revs,
                };
                hue.lerp(roles.ink, 0.5).intensity(NUMERAL_LIT)
            } else if over_shift {
                red
            } else {
                ink
            };
            // Set digits bring air of their own: without the cells' tracking.
            let style = numeral.paint(paint).tracking(0.0).set_figures();
            // Both digits of a car that revs past 10 000 ("12", not "2").
            let cells = if n < 10 { 1 } else { 2 };
            for sign in [-1.0, 1.0] {
                p.number(vec2(x * -sign + dx, g.numeral_y), n, cells, &style, None);
            }
        }
        let label = TextStyle::new(self.faces.label, LABEL_CAP)
            .paint(ink)
            .align(Align::Center, VAlign::CapMiddle);
        // The tunnel's lines go dark behind the words and the logo: they ran through both.
        let half = p.measure("rpm \u{d7}1000", &label).width * 0.5;
        for (at, half) in [(vec2(g.label_x, g.label_y), half), (g.logo, LOGO_POOL)] {
            p.scoped(|p| {
                p.translate(at + vec2(dx, 0.0));
                p.transform(&Affine::scale_xy(half * 1.3, LABEL_CAP * 1.6));
                p.fill(
                    &Shape::circle(Vec2::ZERO, 1.0),
                    Gradient::radial(Vec2::ZERO, 1.0)
                        .stop(0.0, Color::BLACK.with_alpha(0.9))
                        .stop(0.72, Color::BLACK.with_alpha(0.8))
                        .stop(1.0, Color::TRANSPARENT),
                );
            });
        }
        p.text(vec2(g.label_x + dx, g.label_y), "rpm \u{d7}1000", &label);
        let style = LogoStyle {
            tint: ink,
            text: ink.into(),
            cap: LABEL_CAP,
            ..LogoStyle::new(self.faces.wide)
        };
        logo::draw(
            p,
            Rect::from_center_size(g.logo + vec2(dx, 0.0), vec2(220.0, 44.0)),
            &self.logo,
            &style,
        );
    }

    /// The rims' moments over the glass: the wings' outer slab edges (a steady line in the strip's
    /// red on the limiter only; at rest the glass's own rim is the edge) and the Z-hop glints, wing to
    /// pane to blade.
    fn draw_rims(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, heat: f32) {
        let roles = pal.roles;
        let wings = [self.wing(g, -1.0), self.wing(g, 1.0)];
        let sliver = |p: &mut Painter<'_>, w: &Piece, color: Color| {
            if let Outline::Capsule { b, radius_b, .. } = w.outline {
                let start = if b.x < 0.0 { PI - 0.55 } else { -0.55 };
                p.fill(&Shape::arc(b, radius_b - 4.0, 3.0, start, 1.1, Cap::Round), color);
            }
        };
        // The rims sit at the envelope's edge, where a bloom would spread light past it, so their
        // heat and glints get a drawn halo instead: a wide faint stroke under the bright one.
        if heat > 0.01 && self.strip.limiter.held() {
            let red = self.limiter_hue(pal.shift, pal);
            for w in &wings {
                if let Outline::Capsule { b, radius_b, .. } = w.outline {
                    let start = if b.x < 0.0 { PI - 0.6 } else { -0.6 };
                    let halo = red.intensity(heat * 0.35).fade(0.5);
                    p.fill(&Shape::arc(b, radius_b - 8.0, 12.0, start, 1.2, Cap::Round), halo);
                }
                sliver(p, w, red.intensity(heat));
            }
        }
        let glints = [self.glint(0), self.glint(1), self.glint(2)];
        if glints.iter().all(|&k| k <= 0.0) {
            return;
        }
        let glint = roles.ink.intensity(1.0);
        // Each glint twice: a wide faint pass inward (the halo), then the bright 3 px line.
        for (width, level, inset) in [(10.0, 0.25, 6.0), (3.0, 1.0, 2.0)] {
            if glints[0] > 0.0 {
                for w in &wings {
                    if let Outline::Capsule { b, radius_b, .. } = w.outline {
                        let start = if b.x < 0.0 { PI - 1.0 } else { -1.0 };
                        p.fill(
                            &Shape::arc(b, radius_b - inset, width, start, 2.0, Cap::Round),
                            glint.fade(glints[0] * level),
                        );
                    }
                }
            }
            if glints[1] > 0.0 {
                p.stroke(
                    &Shape::round_rect(self.pane(g).inset(inset), g.pane_radius - inset),
                    glint.fade(glints[1] * level),
                    Stroke::new(width),
                );
            }
            if glints[2] > 0.0 {
                let blade = g.blade.translate(vec2(self.shear_px(Some(3)), 0.0)).inset(inset);
                p.stroke(
                    &Shape::round_rect(blade, blade.height() * 0.5),
                    glint.fade(glints[2] * level),
                    Stroke::new(width),
                );
            }
        }
    }
}

/// Whether this frame resumes as the first one: the first frame, a race edge, or a frame step of
/// `RESUME_DT` or more (the host skipped `update` while the dash was hidden). A NaN step is no gap.
fn resumes(fresh: bool, was_race_on: bool, race_on: bool, dt: f32) -> bool {
    fresh || was_race_on != race_on || dt >= RESUME_DT
}

/// Depth fog on lit ring `i` (board v3): far rings fainter, near rings brighter.
fn fog(i: usize) -> f32 {
    let depth = i as f32 / (RINGS - 1) as f32;
    FOG_FAR + (1.0 - FOG_FAR) * depth
}

/// How many of the puck's 3 caution arcs the brake lights: one from 10%, two from 40%, three
/// from 70%.
fn caution_steps(brake: f32) -> usize {
    [0.1, 0.4, 0.7].iter().filter(|&&t| brake >= t).count()
}

/// Strokes the ring at position `u` round `v` (`widen` px wider than its own stroke) as four straight sides and
/// four corner arcs, so each draw covers only its own band and not the whole ring's box.
fn ring(p: &mut Painter<'_>, g: &Geom, v: Vec2, u: f32, color: Color, widen: f32) {
    let (half, r) = g.ring(u);
    let w = (Geom::ring_stroke_at(u) + widen).max(1.0);
    let (hx, hy) = (half.x, half.y);
    let r = r.min(hx).min(hy);
    for (a, b) in [
        (vec2(-hx + r, -hy), vec2(hx - r, -hy)),
        (vec2(-hx + r, hy), vec2(hx - r, hy)),
        (vec2(-hx, -hy + r), vec2(-hx, hy - r)),
        (vec2(hx, -hy + r), vec2(hx, hy - r)),
    ] {
        if (b - a).length() > 0.5 {
            p.fill(&Shape::line(v + a, v + b, w), color);
        }
    }
    for (c, start) in [
        (vec2(-hx + r, -hy + r), PI),
        (vec2(hx - r, -hy + r), -FRAC_PI_2),
        (vec2(hx - r, hy - r), 0.0),
        (vec2(-hx + r, hy - r), FRAC_PI_2),
    ] {
        if r > 0.5 {
            p.fill(&Shape::arc(v + c, r, w, start, FRAC_PI_2, Cap::Butt), color);
        }
    }
}

/// The thousands the wings can label on a car from `idle` to `max` rpm: the first above idle to
/// the last at or below the limiter.
fn numeral_range(idle: f32, max: f32) -> (i64, i64) {
    let k = |rpm: f32| {
        if rpm.is_finite() {
            (rpm / 1000.0).floor().clamp(0.0, 99.0) as i64
        } else {
            0
        }
    };
    (k(idle) + 1, k(max))
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(VisionSpatialGlass::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_core::shift_sim::SimCar;

    const G: &Geom = &COCKPIT;

    fn revs(rpm: f32, on_limiter: bool, no_shift_cue: bool) -> Signals {
        Signals {
            rpm,
            max_rpm: 8700.0,
            limiter_rpm: 8700.0,
            on_limiter,
            shift_rpm: 8439.0,
            shift_fraction: rpm / 8439.0,
            idle_rpm: 900.0,
            no_shift_cue,
            ..Signals::default()
        }
    }

    #[test]
    fn the_blade_is_steady_at_the_shift_strobes_on_the_limiter_and_shows_no_shift_in_top_gear() {
        let pal = Palette::family(&Tokens::default(), "liquidGlass");
        let lit = |s: &Strip| {
            (0..PODS)
                .filter(|i| s.light(*i, &pal) == Some(pal.shift_lamp()))
                .count()
        };
        let red = |s: &Strip| (0..PODS).filter(|i| s.light(*i, &pal) == s.limiter.red(&pal)).count();
        // RL5: two seconds between the shift point and the limiter: all lit, steady.
        let mut s = Strip::new();
        for _ in 0..120 {
            s.update(&revs(8500.0, false, false), &pal, 120.0, 1.0 / 60.0, false);
            assert_eq!((lit(&s), s.limiter.light()), (PODS, 0.0));
        }
        // RL9, RL13: on the limiter 14 pods are red and steady; the core of the pod over the gear
        // is lit on the first frame and dark three frames later.
        for light in [1.0, 1.0, 1.0, 0.0] {
            s.update(&revs(8680.0, true, false), &pal, 120.0, 1.0 / 60.0, false);
            assert_eq!((red(&s), s.limiter.light()), (PODS - 1, light));
            assert!(s.light(CORE_POD, &pal).is_none());
        }
        // RL17: no shift light in the top gear; the limiter still strobes.
        let mut s = Strip::new();
        s.update(&revs(8500.0, false, true), &pal, 120.0, 1.0 / 60.0, false);
        assert!((0..PODS).all(|i| s.light(i, &pal).is_none()));
        s.update(&revs(8680.0, true, true), &pal, 120.0, 1.0 / 60.0, false);
        assert_eq!((red(&s), s.limiter.light()), (PODS - 1, 1.0));
    }

    #[test]
    fn every_piece_stays_inside_the_envelope() {
        let env = G.envelope;
        let inside =
            |r: Rect| r.min.x >= env.min.x && r.max.x <= env.max.x && r.min.y >= env.min.y && r.max.y <= env.max.y;
        let (half, _) = G.ring((RINGS - 1) as f32);
        let w = Geom::ring_stroke(RINGS - 1) * 0.5;
        assert!(inside(Rect::from_center_size(G.vanish, (half + Vec2::splat(w)) * 2.0)));
        // Each layer at its full shear either way (felt G at the limit).
        let sheared = |r: Rect, layer: usize| {
            let s = SHEAR[layer] * G_LIMIT;
            Rect {
                min: r.min - vec2(s, 0.0),
                max: r.max + vec2(s, 0.0),
            }
        };
        assert!(inside(sheared(G.pane, 1)));
        assert!(inside(sheared(G.blade, 3)));
        assert!(inside(sheared(
            Rect::from_center_size(G.puck, Vec2::splat(2.0 * (G.puck_r + 12.0))),
            2
        )));
        let toe_r = G.wing_outer_r + TOE_DEG * TOE_PX_PER_DEG;
        let wing = Rect {
            min: vec2(G.wing_outer.x - toe_r, G.wing_outer.y - toe_r),
            max: vec2(G.wing_inner.x + G.wing_inner_r, G.wing_outer.y + toe_r),
        };
        assert!(inside(wing), "wing {wing:?} with toe and shear");
    }

    #[test]
    fn a_hidden_gap_resumes_and_a_slow_frame_does_not() {
        // Steady frames down to 20 fps run on: the upshift hop and the gear entry play.
        for dt in [1.0 / 144.0, 1.0 / 60.0, 1.0 / 30.0, 0.05, f32::NAN] {
            assert!(!resumes(false, true, true, dt), "dt {dt}");
        }
        // A gap the host skipped while the dash was hidden: back as on the first frame.
        for dt in [RESUME_DT, 0.25, 3.0, f32::INFINITY] {
            assert!(resumes(false, true, true, dt), "dt {dt}");
        }
        assert!(resumes(true, true, true, 1.0 / 60.0), "the first frame");
        assert!(resumes(false, false, true, 1.0 / 60.0), "the race starts");
        assert!(resumes(false, true, false, 1.0 / 60.0), "the race stops");
    }

    #[test]
    fn the_wings_toe_in_their_far_edges_shorter() {
        assert!(G.wing_inner_r < G.wing_outer_r);
        let toe = (G.wing_outer_r - G.wing_inner_r)
            .atan2(G.wing_inner.x - G.wing_outer.x)
            .to_degrees();
        assert!((4.0..=16.0).contains(&toe), "taper {toe}°");
        // Outer tip at x −700 (board); the inner tip stops short of the pane (glass never sits on
        // glass), even with the pane sheared to its limit.
        assert!((G.wing_outer.x - G.wing_outer_r + 700.0).abs() < 0.5);
        let pane_reach = G.pane.min.x - SHEAR[1] * G_LIMIT;
        assert!(
            G.wing_inner.x + G.wing_inner_r < pane_reach - 4.0,
            "wing tip meets the pane"
        );
    }

    #[test]
    fn the_rings_recede_to_the_vanishing_point() {
        let mut last = 0.0;
        for i in 0..RINGS {
            let s = Geom::ring_scale(i as f32);
            assert!(s > last, "ring {i} scale {s}");
            last = s;
        }
        assert!((Geom::ring_scale((RINGS - 1) as f32) - 1.0).abs() < 1e-6);
        // Board v5: even the farthest ring frames the pane, so every ring of the rev range shows.
        let (far, _) = G.ring(0.0);
        assert!(
            G.vanish.x - far.x < G.pane.min.x + G.core_inset,
            "ring 0's sides ({} px) clear the pane's core",
            far.x
        );
    }

    #[test]
    fn a_high_revving_cars_wing_numerals_never_touch() {
        let ev = SimCar::EV_SINGLE;
        for (idle, max) in [
            (800.0, 8000.0),
            (1000.0, 18_000.0),
            (900.0, 12_500.0),
            (700.0, 4500.0),
            (ev.idle_rpm, ev.engine_max_rpm),
        ] {
            let step = G.numeral_step(idle, max);
            let (first, last) = numeral_range(idle, max);
            let xs: Vec<(i64, f32)> = (first..=last)
                .filter(|n| n % step == 0)
                .filter_map(|n| G.numeral_at(n, idle, max).map(|x| (n, x)))
                .collect();
            assert!(!xs.is_empty(), "{max} rpm car: at least one numeral");
            if (idle, max) == (ev.idle_rpm, ev.engine_max_rpm) {
                // F30: zero idle must not add a zero label or thin the scale to a single mark.
                assert_eq!((first, last), (1, 16));
                assert!(xs.iter().map(|&(n, _)| n).eq([5, 10, 15]), "{xs:?}");
                assert_eq!(G.numeral_at(last, idle, max), Some(G.ribbon_out));
                assert!(G.numeral_at(last + 1, idle, max).is_none());
            }
            for w in xs.windows(2) {
                let digits = |n: i64| if n >= 10 { 2.0 } else { 1.0 };
                let need = (digits(w[0].0) + digits(w[1].0)) * 0.5 * NUMERAL_ADVANCE * NUMERAL_CAP;
                assert!(
                    (w[1].1 - w[0].1).abs() >= need + NUMERAL_GAP,
                    "{max} rpm, step {step}: {w:?}"
                );
            }
        }
        assert_eq!(G.numeral_step(800.0, 8000.0), 1, "an everyday car keeps every thousand");
        assert!(
            G.numeral_step(1000.0, 18_000.0) > 1,
            "an 18 000 rpm car thins its numerals"
        );
    }

    #[test]
    fn a_4500_rpm_shift_follows_the_drivers_setting_and_leaves_room_for_the_limiter() {
        use fh6_core::shift_learn::{CarRevs, RevOverrides, ShiftSource};
        use fh6_core::{AppConfig, FH6TelemetryData};
        use fh6_kit::SignalSmoother;

        // The profile gives a 5000 rpm cut. The packet maximum remains 600 rpm higher.
        let car = SimCar::DISPLAY_GAP.retuned(-2400.0);
        let revs = CarRevs {
            car_ordinal: car.ordinal,
            overrides: RevOverrides {
                gear_count: Some(car.gears),
                limiter_rpm: Some(car.cut_rpm),
                ..RevOverrides::default()
            },
            ..CarRevs::default()
        };
        let config = AppConfig {
            shift_point_pct: Some(0.90),
            ..AppConfig::default()
        };
        let tokens = Tokens::default();
        let pal = Palette::family(&tokens, "liquidGlass");
        let mut smoother = SignalSmoother::new();
        let mut strip = Strip::new();
        let dt = 1.0 / 60.0;
        // Cross the shift point both ways, then pass the kit's 98.5% limiter entry and lift.
        for (rpm, shift_lamps, limiting) in [
            (4499.0, 0, false),
            (4500.0, PODS, false),
            (4380.0, PODS, false),
            (4379.0, 0, false),
            (4924.0, PODS, false),
            (4925.0, 0, true),
            (5000.0, 0, true),
            (4379.0, 0, false),
        ] {
            let data = FH6TelemetryData {
                is_race_on: 1,
                car_ordinal: car.ordinal,
                gear: 2,
                engine_idle_rpm: car.idle_rpm,
                engine_max_rpm: car.engine_max_rpm,
                current_engine_rpm: rpm,
                ..FH6TelemetryData::default()
            };
            let sig = smoother.update_with_revs(&data, &config, &tokens, &revs, dt);
            assert_eq!((sig.max_rpm, sig.limiter_rpm, sig.shift_rpm), (5600.0, 5000.0, 4500.0));
            assert_eq!(sig.shift_source, ShiftSource::Manual);
            assert!(!sig.top_gear && !sig.no_shift_cue);
            assert_eq!(sig.on_limiter, limiting, "{rpm} rpm");
            strip.update(&sig, &pal, tokens.rev_stages.hysteresis_rpm, dt, LimiterStyle::Steady);
            assert_eq!(strip.limiter.held(), limiting, "{rpm} rpm");
            let lit = (0..PODS).filter(|&i| strip.light(i, &pal) == Some(pal.shift_lamp()));
            assert_eq!(lit.count(), shift_lamps, "{rpm} rpm");
        }
    }

    #[test]
    fn a_single_speed_ev_shows_the_full_rev_span_and_only_the_limiter_cue() {
        use fh6_core::shift_learn::{CarRevs, RevOverrides};
        use fh6_core::{AppConfig, FH6TelemetryData};
        use fh6_kit::SignalSmoother;

        // Same synthetic motor and one-speed profile as dash_gates. Cross a driver's 90% shift
        // point before the limiter, then lift far enough to end the hold.
        let ev = SimCar::EV_SINGLE;
        let revs = CarRevs {
            car_ordinal: ev.ordinal,
            overrides: RevOverrides {
                gear_count: Some(ev.gears),
                no_shift_cue: true,
                ..RevOverrides::default()
            },
            ..CarRevs::default()
        };
        let config = AppConfig {
            shift_point_pct: Some(0.90),
            ..AppConfig::default()
        };
        let tokens = Tokens::default();
        let pal = Palette::family(&tokens, "liquidGlass");
        let mut smoother = SignalSmoother::new();
        let mut strip = Strip::new();
        let dt = 1.0 / 60.0;
        for (rpm, share) in [
            (0.0, 0.0),
            (8000.0, 0.5),
            (15_000.0, 0.9375),
            (ev.cut_rpm, 1.0),
            (8000.0, 0.5),
        ] {
            let data = FH6TelemetryData {
                is_race_on: 1,
                car_ordinal: ev.ordinal,
                gear: 1,
                engine_idle_rpm: ev.idle_rpm,
                engine_max_rpm: ev.engine_max_rpm,
                current_engine_rpm: rpm,
                ..FH6TelemetryData::default()
            };
            let sig = smoother.update_with_revs(&data, &config, &tokens, &revs, dt);
            assert!(sig.top_gear && sig.no_shift_cue);
            assert_eq!(sig.shift_rpm, 14_400.0);
            assert_eq!(rev_fraction(&sig, sig.rpm), share, "{rpm} rpm");
            assert_eq!(sig.on_limiter, rpm == ev.cut_rpm, "{rpm} rpm");
            strip.update(&sig, &pal, 120.0, dt, LimiterStyle::Steady);
            if sig.on_limiter {
                assert_eq!(strip.limiter.light(), 1.0);
                assert!(strip.light(0, &pal).is_some());
                assert_eq!(strip.light(0, &pal), strip.limiter.red(&pal));
            } else {
                assert_eq!(sig.rpm >= sig.shift_rpm, rpm == 15_000.0);
                assert_eq!(strip.limiter.light(), 0.0);
                assert!((0..PODS).all(|i| strip.light(i, &pal).is_none()), "{rpm} rpm");
            }
        }
    }

    #[test]
    fn tenth_gear_and_kmh_fit_the_pane() {
        let clear = G.pane.inset(24.0);
        // Two tabular digits of the gear, and the speed's three cells with the unit after them.
        let gear_half = 2.0 * NUMERAL_ADVANCE * G.gear_cap * 0.5;
        assert!(gear_half <= clear.max.x, "\"10\" is {gear_half} px either side");
        let speed_right = 1.5 * NUMERAL_ADVANCE * G.speed_cap + 16.0 + 4.0 * 0.75 * LABEL_CAP;
        assert!(speed_right <= clear.max.x, "KM/H ends at {speed_right} px");
    }

    #[test]
    fn the_pods_sit_on_the_blade_evenly() {
        let c = G.pod_centers();
        for w in c.windows(2) {
            assert!((w[1].x - w[0].x - G.pod_pitch).abs() < 1e-3);
        }
        for p in c {
            let r = Rect::from_center_size(p, G.pod);
            assert!(r.min.x >= G.blade.min.x && r.max.x <= G.blade.max.x, "pod {r:?}");
            assert!(r.min.y >= G.blade.min.y && r.max.y <= G.blade.max.y, "pod {r:?}");
        }
        assert!((c[PODS / 2].x).abs() < 1.0, "the middle pod is centred");
    }

    #[test]
    fn every_digit_on_the_pane_sits_in_its_flat_clear_middle() {
        let clear = G.pane.inset(24.0);
        let gear_top = G.gear_baseline - G.gear_cap;
        assert!(gear_top >= clear.min.y && G.gear_baseline <= clear.max.y);
        let speed_top = G.speed_baseline - G.speed_cap;
        // Board v4: the speed reads on top, under the shift lights, the hero gear below it.
        assert!(speed_top >= clear.min.y && G.speed_baseline < gear_top);
    }

    #[test]
    fn the_wing_numerals_and_ribbon_land_on_the_wings_clear_of_the_pane() {
        // A 800 to 8000 rpm car shows 1 to 8, each over its place on the ribbon.
        for n in 1..=8 {
            let x = G.numeral_at(n, 800.0, 8000.0).expect("on the ribbon");
            let half = 0.5 * NUMERAL_ADVANCE * NUMERAL_CAP;
            assert!(
                x + half <= G.pane.min.x - 30.0,
                "{n} at {x} is within 30 px of the pane"
            );
            assert!(
                x - half >= G.wing_outer.x - G.wing_outer_r + 8.0,
                "{n} at {x} leaves the wing"
            );
        }
        assert!(G.numeral_at(9, 800.0, 8000.0).is_none(), "past the limiter");
        // The ribbon runs inside the wing's glass, from the pane side outward.
        let wing_top_at = |x: f32| {
            let k = (x - G.wing_inner.x) / (G.wing_outer.x - G.wing_inner.x);
            G.wing_inner.y - (G.wing_inner_r + (G.wing_outer_r - G.wing_inner_r) * k.clamp(0.0, 1.0))
        };
        for x in [G.ribbon_in, G.ribbon_out] {
            assert!(x < G.wing_inner.x + G.wing_inner_r && x > G.wing_outer.x - G.wing_outer_r);
            assert!(
                G.numeral_y - NUMERAL_CAP * 0.5 > wing_top_at(x),
                "numerals inside the wing at {x}"
            );
        }
        assert!(G.ribbon_x(0.0) == G.ribbon_in && G.ribbon_x(1.0) == G.ribbon_out);
    }

    #[test]
    fn the_brake_steps_the_caution_arcs() {
        assert_eq!(caution_steps(0.0), 0);
        assert_eq!(caution_steps(0.15), 1);
        assert_eq!(caution_steps(0.5), 2);
        assert_eq!(caution_steps(1.0), 3);
    }

    #[test]
    fn the_yaw_is_derived_from_lateral_g_over_speed() {
        assert_eq!(derived_yaw(1.0, 0.5), 0.0);
        assert!((derived_yaw(1.0, G0) - 1.0).abs() < 1e-6);
        assert_eq!(derived_yaw(f32::NAN, 20.0), 0.0);
    }

    #[test]
    fn static_ink_never_brightens_and_caps_white() {
        let white = Color::linear(1.0, 1.0, 1.0, 1.0);
        assert!(static_ink(white, 1.0).luminance() <= STATIC_LUMA + 1e-4);
        let dim = white.intensity(0.05);
        assert_eq!(static_ink(dim, 1.0), dim);
    }

    #[test]
    fn the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold() {
        let theme = fh6_core::ClusterTheme::VisionSpatialGlass;
        crate::no_gpu::assert_strip_on_the_limiter(
            theme,
            VisionSpatialGlass::new,
            |dash| dash.strip.limiter,
            |dash, pal| dash.strip.lights.color_of(0, pal),
        );
        assert!(LIMITER_CORE.reach().x <= 42.0, "RL13: {:?}", LIMITER_CORE.reach());
        crate::no_gpu::assert_every_lamp_on_the_limiter(
            theme,
            VisionSpatialGlass::new,
            PODS,
            &[CORE_POD],
            |dash| dash.strip.limiter,
            |dash, pal, i| dash.strip.light(i, pal),
        );
        crate::no_gpu::assert_rev_light_stays_through_a_bounce(theme, VisionSpatialGlass::new, |d| d.tunnel.fill());
    }

    #[test]
    fn nothing_says_shift_in_the_top_gear() {
        // RL17: the tunnel, the rev bars and their numerals take the shift colour past this share.
        let theme = fh6_core::ClusterTheme::VisionSpatialGlass;
        let mut seen = [0_u32; 2];
        crate::no_gpu::drive_bounce_to_its_end(theme, VisionSpatialGlass::new, None, |i, dash, _| {
            let top = i >= crate::review::REVS_BOUNCE_PHASES[3].end;
            assert_eq!(dash.shift_share() > 1.0, top, "frame {i}: {}", dash.shift_share());
            seen[usize::from(top)] += 1;
        });
        assert!(seen.iter().all(|&n| n > 40), "{seen:?}");
    }

    #[test]
    fn the_balls_on_the_wings_follow_the_revs_through_a_bounce() {
        let theme = fh6_core::ClusterTheme::VisionSpatialGlass;
        let style = fh6_kit::LimiterStyle::Strobe;
        let mut fills = Vec::new();
        crate::no_gpu::drive_bounce(theme, VisionSpatialGlass::new, style, |i, dash, _| {
            if (72..102).contains(&i) {
                fills.push(dash.rev.fill());
            }
        });
        let (low, high) = fills.iter().fold((1.0_f32, 0.0_f32), |(l, h), &f| (l.min(f), h.max(f)));
        assert!(high - low > 0.03, "8% bounce: {low} to {high}");
    }
}
