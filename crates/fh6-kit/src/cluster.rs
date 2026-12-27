//! Cluster contract v2: what every cluster implements, what it receives each frame, and where
//! it is placed on screen.
//!
//! ```text
//! host, per frame:   signals = smoother.update(&telemetry, &config, dt)
//!                    cluster.update(&FrameInput { .. })        // &mut self: springs, state
//!                    let mut p = kit.begin_frame(&layout)
//!                    cluster.draw(&mut p, &layout)              // &self: record shapes
//!                    kit.render(..)                             // one batched GPU frame
//! ```
use crate::anim::Smoothed;
use crate::family::Family;
use crate::images::Images;
use crate::math::{finite_or, vec2, Affine, Rect, Vec2};
use crate::mesh::Meshes;
use crate::paint::ImageId;
use crate::painter::Painter;
use crate::palette::Palette;
use crate::text::{FontId, Fonts};
use crate::tokens::Tokens;
use fh6_core::binnacle::DashFace;
use fh6_core::config::{SafeZone, SHIFT_POINT_MAX, SHIFT_POINT_MIN};
use fh6_core::fit::{clamp_anchor, FitView, ViewPlacement, COCKPIT_ANCHOR};
use fh6_core::shift_learn::LIMITER_ONLY_PCT;
pub use fh6_core::shift_learn::{CarRevs, ShiftSource};
use fh6_core::stencil::ref_to_target;
use fh6_core::{AppConfig, ClusterTheme, FH6TelemetryData};

/// Reference height of the authoring space (4K).
pub const REF_HEIGHT: f32 = 2160.0;
/// Reference width of the authoring space (4K).
pub const REF_WIDTH: f32 = 3840.0;

/// The camera view a cluster is shown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum View {
    /// Wheel-less cockpit `[3]`: the cluster sits in the steering-column gap.
    #[default]
    Cockpit,
    /// Hood `[4]`: wider, lower, frameless; scrim forced to 0%.
    Hood,
    /// Chase cameras: the optional floating HUD at `ChaseAnchorX/Y`, no scrim.
    Chase,
}

impl View {
    /// The view for a camera ring index (`3` cockpit, `4` hood, others chase).
    #[must_use]
    pub fn from_camera_index(index: i32) -> Self {
        match index {
            4 => View::Hood,
            3 => View::Cockpit,
            _ => View::Chase,
        }
    }

    /// The matching `fh6_core` fit view.
    #[must_use]
    pub fn fit_view(self) -> FitView {
        match self {
            View::Cockpit => FitView::Cockpit,
            View::Hood => FitView::Hood,
            View::Chase => FitView::Chase,
        }
    }
}

/// Where and how large a cluster is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    /// Anchor in target pixels.
    pub anchor: Vec2,
    /// Target pixels per local unit (user scale x target height / 2160).
    pub scale: f32,
    /// User height offset in local units (positive raises the cluster).
    pub height_offset: f32,
    /// The view.
    pub view: View,
    /// The envelope the cluster must stay inside, in local units around the anchor.
    pub envelope: Rect,
    /// Safe zone in target pixels (tokens: 40 px bottom, 160 px sides at 4K).
    pub safe: Rect,
    /// Target size in pixels.
    pub target: (u32, u32),
    /// The dash draws its compact layout: the car's opening is too small to read its full one in
    /// (`docs/design/SCRIM_FIT.md` §2c). Only ever set for a dash whose binnacle row names one.
    pub compact: bool,
}

impl Layout {
    /// The layout for `view` from the config: the view's anchor (authored at 4K), user scale
    /// (`ClusterScale` x the view's scale, 0.70–1.40), height offset (±240, local units) and
    /// safe zone, with the anchor clamped so the view's envelope never leaves the screen.
    ///
    /// This is the view's own place. A host that shows a catalog dash asks
    /// `fh6_clusters::placement::layout` instead, which also knows the dashes that sit elsewhere.
    #[must_use]
    pub fn from_config(config: &AppConfig, tokens: &Tokens, view: View, target: (u32, u32)) -> Self {
        Self::from_config_offset(config, tokens, view, target, Vec2::ZERO)
    }

    /// [`Layout::from_config`] with the view's anchor moved by `offset` (px at 4K, y down). The
    /// move goes on top of the driver's own anchor and under their height offset and scale, and
    /// the anchor is clamped after it, so the envelope still never leaves the screen.
    #[must_use]
    pub fn from_config_offset(
        config: &AppConfig,
        tokens: &Tokens,
        view: View,
        target: (u32, u32),
        offset: Vec2,
    ) -> Self {
        let (w, h) = (target.0.max(1) as f32, target.1.max(1) as f32);
        // v2 sizes are authored at user scale 1.0 (tokens); `CockpitScale` and `BonnetScale` are
        // v1 authoring multipliers and do not apply to kit clusters.
        let place = ViewPlacement::from_config(config, view.fit_view());
        let envelope = match view {
            View::Hood => tokens.layout.hood_envelope,
            View::Cockpit | View::Chase => tokens.layout.cockpit_envelope,
        };
        let k = h / REF_HEIGHT;
        let scale = place.scale * k;
        let safe = SafeZone {
            side_px: place.safe.side_px * k,
            top_px: place.safe.top_px * k,
            bottom_px: place.safe.bottom_px * k,
        };
        let (ax, ay) = clamp_anchor(
            (
                (place.anchor.0 + offset.x) * w / REF_WIDTH,
                (place.anchor.1 + offset.y) * k,
            ),
            (envelope.min.x, envelope.min.y, envelope.max.x, envelope.max.y),
            scale,
            place.height_offset_px,
            (w, h),
            safe,
        );
        Self {
            anchor: vec2(ax, ay),
            scale,
            height_offset: place.height_offset_px,
            view,
            envelope,
            safe: Rect::from_points(
                vec2(safe.side_px, safe.top_px),
                vec2(w - safe.side_px, h - safe.bottom_px),
            ),
            target,
            compact: false,
        }
    }

    /// This cockpit layout with the dash set into the car's own binnacle
    /// ([`DashFace::in_binnacle`]). `None` where it keeps its own placement: another view, a car
    /// with no fit, or a binnacle too small for the dash's figures.
    ///
    /// The driver's anchor, height and scale still move and size it from there (the scale about
    /// the middle of the dash). What has to stay in the safe zone is what the dash lights, which
    /// is smaller than the view's envelope.
    #[must_use]
    pub fn in_binnacle(&self, config: &AppConfig, face: &DashFace) -> Option<Self> {
        if self.view != View::Cockpit {
            return None;
        }
        let (k, dx) = ref_to_target(self.target);
        let at = face.in_binnacle(config, self.safe.max.y / k)?;
        let place = ViewPlacement::from_config(config, FitView::Cockpit);
        let scale = at.scale * place.scale;
        let (x0, y0, x1, y1) = face.marks;
        let shrink = at.scale - scale;
        let anchor = (
            at.anchor.0 + 0.5 * (x0 + x1) * shrink + place.anchor.0 - COCKPIT_ANCHOR.0,
            at.anchor.1 + 0.5 * (y0 + y1) * shrink + place.anchor.1 - COCKPIT_ANCHOR.1,
        );
        let (w, h) = (self.target.0.max(1) as f32, self.target.1.max(1) as f32);
        let (ax, ay) = clamp_anchor(
            (anchor.0 * k + dx, anchor.1 * k),
            face.marks,
            scale * k,
            self.height_offset,
            (w, h),
            SafeZone {
                side_px: self.safe.min.x,
                top_px: self.safe.min.y,
                bottom_px: h - self.safe.max.y,
            },
        );
        Some(Self {
            anchor: vec2(ax, ay),
            scale: scale * k,
            ..*self
        })
    }

    /// The least plate that holds `face` drawn through this layout, with `carbon` px of it
    /// showing all round: `(x0, y0, x1, y1)` in 4K reference px, for `ScrimFit::holding`.
    #[must_use]
    pub fn plate_box(&self, face: &DashFace, carbon: f32) -> (f32, f32, f32, f32) {
        let (k, dx) = ref_to_target(self.target);
        let (x0, y0, x1, y1) = face.marks;
        let (lo, hi) = (self.to_target(vec2(x0, y0)), self.to_target(vec2(x1, y1)));
        let edge = face.clear_px() + carbon;
        (
            (lo.x - dx) / k - edge,
            lo.y / k - edge,
            (hi.x - dx) / k + edge,
            hi.y / k + edge,
        )
    }

    /// A layout centred at `anchor` (target px) with `scale` px per local unit (tests, tools).
    #[must_use]
    pub fn centered(anchor: Vec2, scale: f32, target: (u32, u32)) -> Self {
        let h = target.1.max(1) as f32;
        let k = h / REF_HEIGHT;
        Self {
            anchor,
            scale,
            height_offset: 0.0,
            view: View::Cockpit,
            envelope: Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0),
            safe: Rect::from_points(vec2(160.0 * k, 0.0), vec2(target.0 as f32 - 160.0 * k, h - 40.0 * k)),
            target,
            compact: false,
        }
    }

    /// Local units to target pixels.
    #[must_use]
    pub fn transform(&self) -> Affine {
        Affine::scale(self.scale).then(&Affine::translate(vec2(
            self.anchor.x,
            self.anchor.y - self.height_offset * self.scale,
        )))
    }

    /// A local point in target pixels.
    #[must_use]
    pub fn to_target(&self, p: Vec2) -> Vec2 {
        self.transform().apply(p)
    }
}

/// A gear as shown on a cluster.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Gear {
    /// Reverse.
    Reverse,
    /// Neutral.
    #[default]
    Neutral,
    /// A forward gear (1..=10).
    Forward(u8),
}

impl Gear {
    /// From the telemetry byte (0 = reverse, 1..=10 forward, anything else neutral).
    #[must_use]
    pub fn from_raw(raw: u8) -> Self {
        match raw {
            0 => Gear::Reverse,
            1..=10 => Gear::Forward(raw),
            _ => Gear::Neutral,
        }
    }

    /// The label: `R`, `N` or the number.
    #[must_use]
    pub fn label(self) -> &'static str {
        const N: [&str; 11] = ["N", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"];
        match self {
            Gear::Reverse => "R",
            Gear::Neutral => "N",
            Gear::Forward(n) => N.get(usize::from(n)).copied().unwrap_or("N"),
        }
    }
}

pub use fh6_core::config::{LimiterStyle, LogoZone, PowerUnit, SpeedUnit};
pub use fh6_core::TripTotals;

/// Telemetry decoded and smoothed for drawing.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Signals {
    /// True while racing (`IsRaceOn == 1`).
    pub race_on: bool,
    /// The host is displaying its simulated dyno. This never changes the packet's race flag.
    pub dyno: bool,
    /// Speed in display units.
    pub speed: f32,
    /// Speed display unit.
    pub unit: SpeedUnit,
    /// Engine power display unit (`PowerUnit`). A dash that shows power uses this, not the
    /// speed unit.
    pub power_unit: PowerUnit,
    /// Speed in m/s.
    pub speed_ms: f32,
    /// Engine rpm.
    pub rpm: f32,
    /// Engine rpm change rate (rpm/s), for needle feed-forward.
    pub rpm_rate: f32,
    /// Limiter rpm (`EngineMaxRpm`).
    pub max_rpm: f32,
    /// Idle rpm.
    pub idle_rpm: f32,
    /// Shift rpm (limiter x tokens shift %, or the OSD's shift point). Never above the limiter's
    /// entry threshold ([`LIMITER_IN_PCT`] x [`Signals::limiter_rpm`]), so the limiter state
    /// always implies the shift state.
    pub shift_rpm: f32,
    /// The limiter rpm every rev element marks: `EngineMaxRpm` until the real-game check of what
    /// FH6 sends settles a better source (rev-limiter spec S1). 0 when the packet has no limiter.
    pub limiter_rpm: f32,
    /// True while the engine is on the limiter: a latch that comes on at [`LIMITER_IN_PCT`] x
    /// [`Signals::limiter_rpm`] and goes off below [`LIMITER_OUT_PCT`] x it, so it holds through
    /// the limiter's bounce. The only state a limiter strobe may key on (the shift point is a
    /// steady state; spec RL5, RL7).
    pub on_limiter: bool,
    /// True while the limiter **look** holds: every [`Signals::on_limiter`] frame, and
    /// [`LIMITER_HOLD_S`] after the last one ([`LimiterHold`]). An engine that bounces deeper than
    /// the latch's band leaves the limiter state several times a second, and any large part that
    /// followed `on_limiter` would flash with it (RL13). So the strobing piece keys on
    /// `on_limiter`, and everything else that changes on the limiter keys on this. It implies the
    /// shift look, as the limiter state does. Revs more than a bounce under the limiter
    /// ([`BOUNCE_DEPTH`]) end it at once.
    pub limiter_held: bool,
    /// The highest rpm since the limiter look began, in this gear; 0 while it does not hold. Read
    /// it through [`Signals::light_rpm`].
    pub limiter_peak_rpm: f32,
    /// Where [`Signals::shift_rpm`] comes from this frame: the car's profile, the global OSD
    /// shift point, the learned table, the known limiter alone, or today's fallback (car-aware revs,
    /// rev-limiter spec 5.5; [`fh6_core::shift_learn`]).
    pub shift_source: ShiftSource,
    /// True in the car's top gear (its profile's `GearCount`, else the learned top gear): there
    /// is no gear to shift to (RL17).
    pub top_gear: bool,
    /// True when no shift cue may show (RL17): the top gear, or a car whose profile says
    /// `NoShiftCue`. A dash shows neither its shift state nor a shift strobe then; the limiter
    /// state still shows. There is no EV detection from the packet until the real-game check C.
    pub no_shift_cue: bool,
    /// `rpm / max_rpm`, 0..=1.
    pub rpm_fraction: f32,
    /// `rpm / shift_rpm` (shift-light stages compare against this).
    pub shift_fraction: f32,
    /// Gear.
    pub gear: Gear,
    /// Throttle 0..=1.
    pub throttle: f32,
    /// Brake 0..=1.
    pub brake: f32,
    /// Clutch 0..=1.
    pub clutch: f32,
    /// Handbrake 0..=1.
    pub handbrake: f32,
    /// Lateral G (smoothed; positive = acceleration to the right).
    pub g_lat: f32,
    /// Longitudinal G (smoothed; positive = accelerating).
    pub g_long: f32,
    /// Body slip angle in degrees (smoothed).
    pub slip_deg: f32,
    /// Yaw rate in rad/s.
    pub yaw_rate: f32,
    /// World position (metres).
    pub position: [f32; 3],
    /// Car ordinal.
    pub car_ordinal: i32,
    /// The trip in this car so far: distance, driving time and peak power. The receive thread
    /// counts it, also while no dash shows ([`fh6_core::trip`]); the host copies it here from the
    /// frame's `trip`, and the smoother leaves it empty.
    pub trip: TripTotals,
}

impl Signals {
    /// Whether the dash's limiter light runs this frame in the driver's `style`
    /// (`FrameInput::limiter_style`; the note under RL13). The strobe runs on
    /// [`Signals::on_limiter`] itself, so it is lit on the limiter's first frame and gone with its
    /// last. The breath and the steady light run on [`Signals::limiter_held`]: an engine that
    /// bounces off its limiter neither starts the breath again nor switches the light off and on.
    /// Feed a [`crate::StrobeClock`] or the dash's own clock with it. Everything on the dash that is
    /// not the limiter light reads [`Signals::limiter_held`] in every style.
    #[must_use]
    pub fn limiter_light_on(&self, style: LimiterStyle) -> bool {
        match style {
            LimiterStyle::Strobe => self.on_limiter,
            LimiterStyle::Breath | LimiterStyle::Steady => self.on_limiter || self.limiter_held,
        }
    }

    /// Whether the shift look stays on although the revs dipped under the shift point: the engine
    /// bounces off its limiter ([`Signals::limiter_held`]). Without this a shift strip would drop
    /// to its build-up colours and back several times a second. Never with
    /// [`Signals::no_shift_cue`].
    #[must_use]
    pub fn shift_look_holds(&self) -> bool {
        self.limiter_held && !self.no_shift_cue
    }

    /// The revs as **light** shows them: the head of a ribbon, the outermost lit ring. They are
    /// [`Signals::rpm`], and while the limiter look holds the highest point the engine reached
    /// there, so the light does not jump back and forth with the bounce. Figures and hard
    /// pointers show [`Signals::rpm`] itself.
    #[must_use]
    pub fn light_rpm(&self) -> f32 {
        if self.limiter_held {
            self.rpm.max(self.limiter_peak_rpm)
        } else {
            self.rpm
        }
    }
}

/// How far under its limiter a bouncing engine's revs still count as the bounce, as a share of the
/// limiter: the deepest bounce the review runs is 8% (`fh6_clusters::review::REVS_BOUNCE_PHASES`).
/// Lower revs are a lift, and everything [`Signals::limiter_held`] holds ends on that frame.
pub const BOUNCE_DEPTH: f32 = 0.10;

/// The limiter state comes on at this fraction of [`Signals::limiter_rpm`] (the shared fallback
/// of the rev-limiter spec, S1 and risk 5: the 03 review state, 8,680 of 8,700, still strobes).
pub const LIMITER_IN_PCT: f32 = 0.985;
/// The limiter state goes off below this fraction of [`Signals::limiter_rpm`], so a bounce off
/// the cut never drops it.
pub const LIMITER_OUT_PCT: f32 = 0.975;
/// Below this `EngineMaxRpm` the packet carries no usable limiter (menus, an unknown car): no
/// limiter state, and the shift point is not clamped.
pub const MIN_LIMITER_RPM: f32 = 1000.0;

/// The limiter latch of [`Signals::on_limiter`]: on at [`LIMITER_IN_PCT`] x `limiter_rpm`, off
/// below [`LIMITER_OUT_PCT`] x it. With no usable limiter (`limiter_rpm` under
/// [`MIN_LIMITER_RPM`]) it is off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LimiterLatch {
    on: bool,
}

impl LimiterLatch {
    /// Advances with this frame's rpm and limiter rpm; returns whether the engine is on the
    /// limiter.
    pub fn update(&mut self, rpm: f32, limiter_rpm: f32) -> bool {
        let (rpm, limiter) = (finite_or(rpm, 0.0), finite_or(limiter_rpm, 0.0));
        self.on = if limiter < MIN_LIMITER_RPM {
            false
        } else if rpm >= LIMITER_IN_PCT * limiter {
            true
        } else if rpm < LIMITER_OUT_PCT * limiter {
            false
        } else {
            self.on
        };
        self.on
    }

    /// True while on the limiter.
    #[must_use]
    pub fn on(&self) -> bool {
        self.on
    }
}

/// How long the limiter look ([`Signals::limiter_held`]) outlasts the last limiter frame, in
/// seconds (rev-limiter spec, the note under RL13).
pub const LIMITER_HOLD_S: f32 = 0.5;

/// The hold behind [`Signals::limiter_held`]: on with the limiter state, and for
/// [`LIMITER_HOLD_S`] after its last frame. A gear change ends it at once, and the revs that are
/// still up there in the new gear start no new hold: only the next time the engine reaches the
/// limiter does.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LimiterHold {
    /// Seconds left after the last limiter frame.
    left: f32,
    /// True from a gear change made on the limiter until the limiter state goes off.
    falling: bool,
}

impl LimiterHold {
    /// Advances with this frame's limiter state ([`LimiterLatch`]). `ends` is true on a frame that
    /// ends the look at once: a gear change, or revs no limiter bounce reaches. Returns whether
    /// the limiter look holds; it always does while `on_limiter` is set.
    pub fn update(&mut self, on_limiter: bool, ends: bool, dt: f32) -> bool {
        if ends {
            self.left = 0.0;
            self.falling = on_limiter;
        }
        if on_limiter {
            if !self.falling {
                self.left = LIMITER_HOLD_S;
            }
            return true;
        }
        self.falling = false;
        self.left = (self.left - finite_or(dt, 0.0).max(0.0)).max(0.0);
        self.left > 0.0
    }
}

/// The effective shift rpm for `limiter_rpm` at `shift_pct`: never above the limiter's entry
/// threshold, so the limiter implies the shift at any OSD shift point (spec S1 and RL6). It
/// never lifts the limiter to make room (never `max(limiter, shift + 120)`). With no usable
/// limiter it is `limiter_rpm x shift_pct`, as before.
#[must_use]
pub fn effective_shift_rpm(limiter_rpm: f32, shift_pct: f32) -> f32 {
    let limiter = finite_or(limiter_rpm, 0.0).max(0.0);
    let shift = limiter * finite_or(shift_pct, 0.97).clamp(0.5, 1.0);
    if limiter >= MIN_LIMITER_RPM {
        shift.min(LIMITER_IN_PCT * limiter)
    } else {
        shift
    }
}

/// Width in rpm of the steady shift state under the limiter's entry for an automatic shift point
/// (a learned one, or 0.99 x a known limiter): one shift release hysteresis (tokens
/// `revStages.hysteresisRpm`, 120; [`crate::tokens::RevStages::DEFAULT_HYSTERESIS_RPM`]).
pub const AUTO_SHIFT_WINDOW_RPM: f32 = crate::tokens::RevStages::DEFAULT_HYSTERESIS_RPM;

/// The highest shift rpm an automatic shift point (learned, or limiter-only) may take for
/// `limiter_rpm`: [`AUTO_SHIFT_WINDOW_RPM`] under the limiter's entry threshold, so the steady
/// shift state (RL5) always shows before the limiter state. Without the window, 0.99 x a learned
/// cut is clamped to the limiter's entry itself, and the shift and limiter states come on the
/// same frame (adoption audit, risk 1). With no usable limiter there is no cap (`f32::MAX`).
#[must_use]
pub fn auto_shift_cap(limiter_rpm: f32) -> f32 {
    let limiter = finite_or(limiter_rpm, 0.0);
    if limiter >= MIN_LIMITER_RPM {
        (LIMITER_IN_PCT * limiter - AUTO_SHIFT_WINDOW_RPM).max(0.5 * limiter)
    } else {
        f32::MAX
    }
}

/// Turns raw telemetry into [`Signals`], smoothing the noisy channels (G, slip).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SignalSmoother {
    g_lat: Smoothed<f32>,
    g_long: Smoothed<f32>,
    slip: Smoothed<f32>,
    rpm_rate: Smoothed<f32>,
    last_rpm: Option<f32>,
    limiter: LimiterLatch,
    limiter_hold: LimiterHold,
    limiter_peak: f32,
    /// The car revs in use (taken on a gear or car change, under the first stage, or with the
    /// race off).
    held_revs: Option<CarRevs>,
    last_gear: Option<Gear>,
    last_shift_rpm: f32,
}

impl Default for SignalSmoother {
    fn default() -> Self {
        Self::new()
    }
}

impl SignalSmoother {
    /// Smoothing with 60 ms (G), 80 ms (slip) and 40 ms (rpm rate) time constants.
    #[must_use]
    pub fn new() -> Self {
        Self {
            g_lat: Smoothed::new(0.0, 0.06),
            g_long: Smoothed::new(0.0, 0.06),
            slip: Smoothed::new(0.0, 0.08),
            rpm_rate: Smoothed::new(0.0, 0.04),
            last_rpm: None,
            limiter: LimiterLatch::default(),
            limiter_hold: LimiterHold::default(),
            limiter_peak: 0.0,
            held_revs: None,
            last_gear: None,
            last_shift_rpm: 0.0,
        }
    }

    /// Advances by `dt` with a new telemetry sample, with nothing known about the car's revs
    /// (`CarRevs::default()`): today's shift and limiter values, bit for bit.
    pub fn update(&mut self, data: &FH6TelemetryData, config: &AppConfig, tokens: &Tokens, dt: f32) -> Signals {
        self.update_with_revs(data, config, tokens, &CarRevs::default(), dt)
    }

    /// Advances by `dt` with a new telemetry sample and what is known about the car's revs (its
    /// profile and learned table; [`fh6_core::shift_learn`]). The shift point comes from the
    /// first of: the profile's `ShiftRpmByGear` for this gear, its `ShiftRpm`, its
    /// `ShiftPointPct`; the global OSD `ShiftPointPct`; the learned point for this gear; 0.99 x
    /// a known limiter; today's tokens fraction x `EngineMaxRpm`. A shift point never sits above
    /// the limiter's entry threshold. New revs are taken on a gear change, a car change, or
    /// while the rpm is under the first stage, so a mark never moves under the driver mid-pull;
    /// with the race off (the OSD's live view) nobody is driving, and they are taken at once.
    pub fn update_with_revs(
        &mut self,
        data: &FH6TelemetryData,
        config: &AppConfig,
        tokens: &Tokens,
        revs: &CarRevs,
        dt: f32,
    ) -> Signals {
        let f = |v: f32| finite_or(v, 0.0);
        let unit = config.speed_unit;
        let speed_ms = f(data.speed_ms).max(0.0);
        let max_rpm = f(data.engine_max_rpm).max(1.0);
        let rpm = f(data.current_engine_rpm).clamp(0.0, max_rpm * 1.1);
        let rate = match self.last_rpm {
            Some(last) if dt > 1e-4 => (rpm - last) / dt,
            _ => 0.0,
        };
        self.last_rpm = Some(rpm);
        let gear = Gear::from_raw(data.gear);
        let shifted = self.last_gear.is_some_and(|last| last != gear);
        let revs = self.adopt(revs, gear, rpm, data.is_race_on == 1, tokens);
        // The OSD's shift point (`ShiftPointPct`, 0.80..1.00) overrides the tokens' value.
        let osd_pct = config
            .shift_point_pct
            .map(|v| v.clamp(SHIFT_POINT_MIN, SHIFT_POINT_MAX));
        let RevThresholds {
            limiter_rpm,
            shift_rpm,
            source: shift_source,
            top_gear,
            no_shift_cue,
        } = rev_thresholds(&revs, gear, data.engine_max_rpm, osd_pct, tokens.rev_stages.shift_pct);
        let on_limiter = self.limiter.update(rpm, limiter_rpm);
        // Deeper than a bounce there is none left to bridge: the driver lifts, a rewind, a restart.
        let lifted = rpm < (1.0 - BOUNCE_DEPTH) * limiter_rpm;
        let limiter_held = self.limiter_hold.update(on_limiter, shifted || lifted, dt);
        // After a gear change made on the limiter the revs fall: no peak to keep.
        self.limiter_peak = if limiter_held && !self.limiter_hold.falling {
            self.limiter_peak.max(rpm)
        } else {
            0.0
        };
        self.last_shift_rpm = shift_rpm;
        Signals {
            race_on: data.is_race_on == 1,
            dyno: false,
            speed: match unit {
                SpeedUnit::Mph => f(data.speed_mph()),
                SpeedUnit::Kmh => f(data.speed_kmh()),
            }
            .max(0.0),
            unit,
            power_unit: config.power_unit,
            speed_ms,
            rpm,
            rpm_rate: self.rpm_rate.update(rate, dt),
            max_rpm,
            idle_rpm: f(data.engine_idle_rpm).max(0.0),
            shift_rpm,
            limiter_rpm,
            on_limiter,
            limiter_held,
            limiter_peak_rpm: self.limiter_peak,
            shift_source,
            top_gear,
            no_shift_cue,
            rpm_fraction: (rpm / max_rpm).clamp(0.0, 1.0),
            shift_fraction: rpm / shift_rpm.max(1.0),
            gear,
            throttle: data.throttle_pct(),
            brake: data.brake_pct(),
            clutch: data.clutch_pct(),
            handbrake: data.handbrake_pct(),
            g_lat: self.g_lat.update(f(data.lateral_g()), dt),
            g_long: self.g_long.update(f(data.longitudinal_g()), dt),
            slip_deg: self.slip.update(f(data.car_slip_angle_rad()).to_degrees(), dt),
            yaw_rate: f(data.angular_velocity_y),
            position: [f(data.position_x), f(data.position_y), f(data.position_z)],
            car_ordinal: data.car_ordinal,
            trip: TripTotals::default(),
        }
    }

    /// The revs this frame uses: `offered` once it may be taken (spec 5.5 item 4: on a gear or
    /// car change, or while the rpm is under the first stage; at once when nobody is `driving`),
    /// else the ones held.
    fn adopt(&mut self, offered: &CarRevs, gear: Gear, rpm: f32, driving: bool, tokens: &Tokens) -> CarRevs {
        let gear_changed = self.last_gear != Some(gear);
        self.last_gear = Some(gear);
        let take = match &self.held_revs {
            None => true,
            Some(held) if held == offered => false,
            Some(held) => {
                !driving
                    || held.car_ordinal != offered.car_ordinal
                    || gear_changed
                    || rpm < finite_or(tokens.rev_stages.stage1, 0.75) * self.last_shift_rpm
            }
        };
        if take {
            self.held_revs = Some(*offered);
        }
        self.held_revs.unwrap_or(*offered)
    }
}

/// The shift and limiter values of one frame (see [`SignalSmoother::update_with_revs`]).
#[derive(Debug, Clone, Copy, PartialEq)]
struct RevThresholds {
    limiter_rpm: f32,
    shift_rpm: f32,
    source: ShiftSource,
    top_gear: bool,
    no_shift_cue: bool,
}

/// The fallback chain of car-aware revs. With `CarRevs::default()` it gives exactly today's
/// values: the limiter is `EngineMaxRpm`, the shift point `effective_shift_rpm(EngineMaxRpm,
/// pct)`.
fn rev_thresholds(
    revs: &CarRevs,
    gear: Gear,
    engine_max_rpm: f32,
    osd_pct: Option<f32>,
    tokens_pct: f32,
) -> RevThresholds {
    let engine_max = finite_or(engine_max_rpm, 0.0);
    // `max_rpm` of the smoother: the scale top, never under 1.
    let scale_max = engine_max.max(1.0);
    let known = revs.known_limiter();
    let limiter_rpm = known.unwrap_or(engine_max.max(0.0));
    let pct_base = known.unwrap_or(scale_max);
    let forward = match gear {
        Gear::Forward(n) => Some(n),
        _ => None,
    };
    let o = &revs.overrides;
    let (shift, source) = if let Some(s) = forward.and_then(|g| o.shift_for(g)) {
        (s, ShiftSource::Profile)
    } else if let Some(s) = o.shift_rpm {
        (s, ShiftSource::Profile)
    } else if let Some(p) = o.shift_point_pct {
        (effective_shift_rpm(pct_base, p), ShiftSource::Profile)
    } else if let Some(p) = osd_pct {
        (effective_shift_rpm(pct_base, p), ShiftSource::Manual)
    } else if let Some(s) = forward.and_then(|g| revs.learned.shift_for(g)) {
        (s, ShiftSource::Learned)
    } else if let Some(l) = known {
        (LIMITER_ONLY_PCT * l, ShiftSource::LimiterOnly)
    } else {
        (effective_shift_rpm(scale_max, tokens_pct), ShiftSource::Fallback)
    };
    // Never above the limiter's entry threshold, so the limiter implies the shift (S1, RL6).
    // For today's values this changes nothing: `effective_shift_rpm` has clamped already.
    let shift_rpm = if limiter_rpm >= MIN_LIMITER_RPM {
        shift.min(LIMITER_IN_PCT * limiter_rpm)
    } else {
        shift
    };
    // An automatic point (learned, or 0.99 x the known limiter) keeps a steady shift window under
    // the limiter's entry (RL5; adoption audit risk 1). A driver's own point (profile, OSD) and
    // the fallback are left as they are.
    let shift_rpm = match source {
        ShiftSource::Learned | ShiftSource::LimiterOnly => shift_rpm.min(auto_shift_cap(limiter_rpm)),
        ShiftSource::Profile | ShiftSource::Manual | ShiftSource::Fallback => shift_rpm,
    };
    let top_gear = forward.is_some_and(|g| revs.is_top_gear(g));
    RevThresholds {
        limiter_rpm,
        shift_rpm,
        source,
        top_gear,
        no_shift_cue: top_gear || o.no_shift_cue,
    }
}

/// The logo shown in a cluster's logo zone, with its fallbacks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Logo {
    /// The brand logo image, when one is loaded.
    pub image: Option<ImageId>,
    /// The brand name (first fallback).
    pub brand_name: String,
    /// The user's custom name (second fallback, and shown in name zones).
    pub custom_name: String,
    /// The brand's image is on its way ([`crate::logo::CarLogo`]): a logo zone draws nothing
    /// yet, so that it never shows the name first and the image a moment later. The names are
    /// already set, for whatever else reads them (a greeting). A dash that draws its logo zone
    /// with its own code draws nothing in it while this is set; [`crate::logo::draw`] does so
    /// by itself.
    pub loading: bool,
    /// What the zone shows (`LogoZone` in the config): the brand, the custom name, or the brand
    /// with the name on a line under it. [`crate::logo::draw`] follows it. A host that fills the
    /// logo with [`crate::logo::CarLogo`] (or [`Logo::with_zone`]) also empties the brand's
    /// image and name for [`LogoZone::Name`], so a dash that draws its logo zone with its own
    /// code shows the custom name through its usual fallback.
    pub zone: LogoZone,
}

impl Logo {
    /// The logo as a host hands it to the clusters for `zone`. For [`LogoZone::Name`] with a
    /// custom name, the brand's image and name are emptied (no allocation) and nothing is
    /// awaited, so every dash's fallback (image, else brand name, else custom name) reaches the
    /// custom name. For [`LogoZone::Tjx`] the logo is a brand like any other to the clusters
    /// ([`LogoZone::Brand`]), and the custom name is emptied: a dash that prints the driver's
    /// name in a second place leaves that place empty beside TJX's own logo. Without a custom
    /// name, or for the other options, only [`Logo::zone`] is set.
    #[must_use]
    pub fn with_zone(mut self, zone: LogoZone) -> Self {
        self.zone = zone;
        match zone {
            LogoZone::Name if !self.custom_name.trim().is_empty() => {
                self.image = None;
                self.brand_name.clear();
                self.loading = false;
            }
            LogoZone::Tjx => {
                self.zone = LogoZone::Brand;
                self.custom_name.clear();
            }
            LogoZone::Brand | LogoZone::Name | LogoZone::Both => {}
        }
        self
    }
}

/// Fonts chosen for this frame (tokens roles, or the user's choice for `display`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontChoice {
    /// Hero numerals.
    pub display: FontId,
    /// Labels and units.
    pub text: FontId,
    /// Wordmarks and the custom name.
    pub wide: FontId,
}

/// Everything a cluster's `update` receives.
#[derive(Debug, Clone, Copy)]
pub struct FrameInput<'a> {
    /// The raw latest packet.
    pub telemetry: &'a FH6TelemetryData,
    /// Decoded and smoothed values.
    pub signals: &'a Signals,
    /// Seconds since the previous frame.
    pub dt: f32,
    /// Seconds since the cluster went live: 0 while it waits for its pictures and letters.
    pub t: f32,
    /// Live config.
    pub config: &'a AppConfig,
    /// Active palette (factory, custom or random).
    pub palette: &'a Palette,
    /// Design tokens.
    pub tokens: &'a Tokens,
    /// Fonts.
    pub fonts: FontChoice,
    /// Logo and names.
    pub logo: &'a Logo,
    /// The current view.
    pub view: View,
    /// How the limiter light shows on the cut: the 10 Hz strobe, the 2 Hz breath or steady, never
    /// off and never beyond RL13 (the driver's `LimiterStyle`, [`LimiterStyle`]). The shared
    /// components take it (`ShiftLights`, `HeroGear` in `fh6_clusters::common`), and
    /// [`crate::Strobe::limiter_light`] reads it for a dash's own limiter light.
    pub limiter_style: LimiterStyle,
    /// The old reduced-flash flag: always `limiter_style.reduced_flash()` (true for Breath and
    /// Steady), and a host sets both. It is kept for the dashes that read only the flag, which
    /// show the 2 Hz breath for Steady until each moves to [`FrameInput::limiter_style`] in its
    /// own thread.
    pub reduced_flash: bool,
}

impl FrameInput<'_> {
    /// This input for a dash that does not show yet ([`crate::Kit::awaiting`]): its time stands
    /// still, so that what it does on its first frames, such as glass that grows in, begins when it
    /// shows.
    #[must_use]
    pub fn held(self) -> Self {
        Self {
            dt: 0.0,
            t: 0.0,
            ..self
        }
    }
}

/// Resources a cluster may load when it is created.
#[derive(Debug)]
pub struct Setup<'a> {
    /// The device.
    pub device: &'a wgpu::Device,
    /// The queue.
    pub queue: &'a wgpu::Queue,
    /// Image store (load textures here).
    pub images: &'a mut Images,
    /// Mesh store (upload glTF cars here).
    pub meshes: &'a mut Meshes,
    /// Fonts.
    pub fonts: &'a mut Fonts,
    /// Tokens.
    pub tokens: &'a Tokens,
    /// The repository / install `assets/` folder, when known.
    pub assets: Option<&'a std::path::Path>,
}

/// The past a dash shows, which its review stills drive first ([`Cluster::history`]).
#[derive(Debug, Clone, Copy)]
pub struct History {
    /// Seconds of driving on screen.
    pub seconds: f32,
    /// Fills in fields this dash reads and the drive leaves at zero (the wheels), from the metres
    /// still to go to the still. Called for every packet of the drive and of the state itself.
    pub road: Option<fn(&mut FH6TelemetryData, f32)>,
}

/// A cluster: per-cluster state updated each frame, drawn with a [`Painter`].
pub trait Cluster {
    /// Advances state (springs, timers) for this frame.
    fn update(&mut self, input: &FrameInput<'_>);

    /// Records this frame's drawing. Coordinates are local (4K px around the anchor).
    fn draw(&self, p: &mut Painter<'_>, layout: &Layout);

    /// True while something still moves without new telemetry (springs settling, strobes), so
    /// the host keeps rendering between packets.
    fn animating(&self) -> bool {
        false
    }

    /// Whether this one build serves every view. When the driver changes the camera and the new
    /// view shows the same dash, the host then keeps it, with whatever it remembers (a trace, a
    /// trail, a lap), and only [`FrameInput::view`] and [`Layout::view`] change. A dash that
    /// says `false` is built again.
    ///
    /// Say `true` only if `update` and `draw` read the view each frame and nothing was loaded
    /// for one view alone. A view that shows nothing (a chase camera without its HUD) is not
    /// updated, so check the packet's timestamp for the time that went by.
    fn keeps_over_view_change(&self) -> bool {
        false
    }

    /// The past this dash shows (a trace, a driven path, a road), or `None` for a dash of the
    /// present moment. A review state is one packet repeated, which would leave that past empty
    /// or flat, so `fh6_clusters::review` drives such a dash up to the state first. The overlay
    /// never asks.
    fn history(&self) -> Option<History> {
        None
    }

    /// The zone of the dash's rank-4 figure in local px under `layout` (the rect its `Geom` table
    /// names for `layout.view`), or `None`. Only a Psychedelic or Abstract dash names one:
    /// `preview-export` measures its colour budget outside this zone, where the colour law of
    /// CATALOG.md lets the figure's hue follow its model. Never called per frame by the host.
    fn figure_zone(&self, layout: &Layout) -> Option<Rect> {
        let _ = layout;
        None
    }
}

/// One row of the cluster registry (the table the Phase 7 setup chat generates).
#[derive(Debug, Clone, Copy)]
pub struct ClusterEntry {
    /// Stable identifier (also the config value).
    pub theme: ClusterTheme,
    /// Display name.
    pub name: &'static str,
    /// Design family.
    pub family: Family,
    /// Builds the cluster, loading its resources.
    pub make: fn(&mut Setup<'_>) -> Box<dyn Cluster>,
}

/// Looks `theme` up in a registry table.
#[must_use]
pub fn find_entry(table: &'static [ClusterEntry], theme: ClusterTheme) -> Option<&'static ClusterEntry> {
    table.iter().find(|e| e.theme == theme)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_core::binnacle::CARBON_PX;

    #[test]
    fn layout_from_config_scales_from_4k() {
        let cfg = AppConfig::default();
        let t = Tokens::default();
        let l4 = Layout::from_config(&cfg, &t, View::Cockpit, (3840, 2160));
        let l1 = Layout::from_config(&cfg, &t, View::Cockpit, (1920, 1080));
        assert!((l4.anchor.x - cfg.cockpit_anchor_x as f32).abs() < 1e-3);
        assert!((l1.anchor.x * 2.0 - l4.anchor.x).abs() < 1e-3);
        assert!((l1.scale * 2.0 - l4.scale).abs() < 1e-5);
        let p = l4.to_target(Vec2::ZERO);
        assert!((p - l4.anchor).length() < 1e-3);
    }

    /// Liquid Glass's bounds.
    const FACE: DashFace = DashFace {
        marks: (-696.0, -364.0, 697.0, 226.0),
        least_scale: 0.52,
        own_case: false,
    };

    /// A car whose fit has a 1265 x 388 opening (a Subaru Legacy's).
    fn fitted() -> AppConfig {
        let body = fh6_core::GaugeShape::round_rect(1290.0, 1577.0, 2550.0, 1965.0, 4.0);
        AppConfig {
            oem_gauge_shapes: fh6_core::Stencil::from_shapes(&[body]),
            ..AppConfig::default()
        }
    }

    /// The dash's marks on a 4K screen, in px, from a layout on any 16:9 target.
    fn marks_4k(l: &Layout) -> Rect {
        let up = 2160.0 / l.target.1 as f32;
        let (x0, y0, x1, y1) = FACE.marks;
        let r = l.transform().apply_rect(&Rect::from_points(vec2(x0, y0), vec2(x1, y1)));
        Rect::from_points(r.min * up, r.max * up)
    }

    #[test]
    fn a_fitted_car_takes_the_dash_into_its_binnacle_on_any_screen() {
        let t = Tokens::default();
        let cfg = fitted();
        for target in [(3840, 2160), (1920, 1080), (2560, 1440)] {
            let own = Layout::from_config(&cfg, &t, View::Cockpit, target);
            let l = own.in_binnacle(&cfg, &FACE).expect("room for the dash");
            let m = marks_4k(&l);
            // The opening's 1260 px less 12 of glass and 20 of carbon a side, on the screen's
            // centre line, with the same carbon over it.
            assert!((m.width() - 1196.0).abs() < 0.1, "{target:?}: {m:?}");
            assert!((m.center().x - 1920.0).abs() < 0.1, "{target:?}: {m:?}");
            assert!((m.min.y - (1577.0 + 32.0)).abs() < 0.1, "{target:?}: {m:?}");
            let (x0, y0, x1, y1) = l.plate_box(&FACE, CARBON_PX);
            for (got, want) in [(x0, 1290.0), (y0, 1577.0), (x1, 2550.0), (y1, m.max.y + 32.0)] {
                assert!((got - want).abs() < 0.1, "{target:?}: {got}, not {want}");
            }
            assert_eq!(l.envelope, own.envelope, "the dash's own space does not change");
        }
        // An ultrawide keeps the binnacle on its centre line, as the plate does.
        let wide = Layout::from_config(&cfg, &t, View::Cockpit, (5120, 2160));
        let wide = wide.in_binnacle(&cfg, &FACE).expect("room for the dash");
        let m = marks_4k(&wide);
        assert!((m.center().x - 2560.0).abs() < 0.1, "{m:?}");
        let (x0, _, x1, _) = wide.plate_box(&FACE, CARBON_PX);
        assert!((0.5 * (x0 + x1) - 1920.0).abs() < 0.1, "{x0} to {x1}");
    }

    #[test]
    fn the_drivers_own_rows_still_move_and_size_a_dash_in_the_binnacle() {
        let t = Tokens::default();
        let at = |cfg: &AppConfig| {
            let own = Layout::from_config(cfg, &t, View::Cockpit, (3840, 2160));
            marks_4k(&own.in_binnacle(cfg, &FACE).expect("room for the dash"))
        };
        let rest = at(&fitted());
        let moved = at(&AppConfig {
            cockpit_anchor_x: 1950,
            cockpit_anchor_y: 1825,
            ..fitted()
        });
        assert!((moved.center() - rest.center() - vec2(30.0, -10.0)).length() < 0.1);
        let smaller = at(&AppConfig {
            cluster_scale: 0.8,
            ..fitted()
        });
        assert!((smaller.width() / rest.width() - 0.8).abs() < 1e-3);
        assert!(
            (smaller.center() - rest.center()).length() < 0.1,
            "it shrinks about its middle"
        );
        let raised = at(&AppConfig {
            cockpit_height_offset_px: 100.0,
            ..fitted()
        });
        assert!(raised.center().y < rest.center().y - 50.0);
        // It never leaves the screen.
        let low = at(&AppConfig {
            cockpit_anchor_y: 2160,
            ..fitted()
        });
        assert!(low.max.y <= 2160.0 - 40.0, "{low:?}");
    }

    #[test]
    fn only_a_cockpit_with_a_fit_and_room_takes_the_dash_in() {
        let t = Tokens::default();
        let cfg = fitted();
        for view in [View::Hood, View::Chase] {
            let own = Layout::from_config(&cfg, &t, view, (3840, 2160));
            assert_eq!(own.in_binnacle(&cfg, &FACE), None, "{view:?}");
        }
        let own = |cfg: &AppConfig| Layout::from_config(cfg, &t, View::Cockpit, (3840, 2160));
        let bare = AppConfig::default();
        assert_eq!(own(&bare).in_binnacle(&bare, &FACE), None, "no fit");
        let small = AppConfig {
            oem_gauge_shapes: fh6_core::Stencil::reference_plate(),
            ..AppConfig::default()
        };
        assert_eq!(own(&small).in_binnacle(&small, &FACE), None, "a GT-R's is too small");
    }

    #[test]
    fn each_view_has_its_own_placement() {
        let t = Tokens::default();
        let cfg = AppConfig {
            cockpit_height_offset_px: 100.0,
            bonnet_cluster_scale: 1.2,
            chase_anchor_x: 1700,
            ..AppConfig::default()
        };
        let c = Layout::from_config(&cfg, &t, View::Cockpit, (3840, 2160));
        assert_eq!(c.height_offset, 100.0);
        assert!(
            (c.to_target(Vec2::ZERO).y - (1835.0 - 100.0)).abs() < 1e-3,
            "positive raises"
        );
        let h = Layout::from_config(&cfg, &t, View::Hood, (3840, 2160));
        assert!((h.scale - 1.2).abs() < 1e-5);
        assert_eq!(h.height_offset, 0.0);
        let ch = Layout::from_config(&cfg, &t, View::Chase, (3840, 2160));
        assert_eq!(ch.anchor, vec2(1700.0, 1900.0));
        assert!((ch.scale - 0.8).abs() < 1e-5, "chase HUD defaults to 0.8");
    }

    #[test]
    fn an_offset_moves_the_anchor_under_the_drivers_own_settings() {
        let t = Tokens::default();
        let cfg = AppConfig {
            cockpit_anchor_x: 1900,
            cockpit_anchor_y: 1800,
            cockpit_height_offset_px: 30.0,
            cluster_scale: 0.9,
            ..AppConfig::default()
        };
        for (target, k) in [((3840u32, 2160u32), 1.0), ((1920, 1080), 0.5)] {
            let at = Layout::from_config(&cfg, &t, View::Cockpit, target);
            assert_eq!(
                Layout::from_config_offset(&cfg, &t, View::Cockpit, target, Vec2::ZERO),
                at
            );
            let moved = Layout::from_config_offset(&cfg, &t, View::Cockpit, target, vec2(40.0, -240.0));
            assert_eq!(moved.anchor, vec2(1940.0 * k, 1560.0 * k));
            assert_eq!(
                Layout {
                    anchor: at.anchor,
                    ..moved
                },
                at,
                "only the anchor moves"
            );
        }
        // A move that would leave the screen stops at its edge.
        let gone = Layout::from_config_offset(&cfg, &t, View::Cockpit, (3840, 2160), vec2(9000.0, -9000.0));
        assert!(gone.to_target(gone.envelope.min).y >= gone.safe.min.y - 0.01);
        assert!(gone.to_target(gone.envelope.max).x <= gone.safe.max.x + 0.01);
    }

    #[test]
    fn the_cluster_never_leaves_the_screen() {
        let t = Tokens::default();
        for (ax, ay, hoff, scale) in [
            (0, 2160, -240.0, 1.4),
            (3840, 0, 240.0, 1.4),
            (-5000, 9000, 0.0, 1.0),
            (1920, 2160, -240.0, 0.7),
        ] {
            let cfg = AppConfig {
                cockpit_anchor_x: ax,
                cockpit_anchor_y: ay,
                cockpit_height_offset_px: hoff,
                cluster_scale: scale,
                ..AppConfig::default()
            };
            for target in [(3840u32, 2160u32), (1920, 1080), (5120, 1440)] {
                let l = Layout::from_config(&cfg, &t, View::Cockpit, target);
                let a = l.to_target(l.envelope.min);
                let b = l.to_target(l.envelope.max);
                let (w, h) = (target.0 as f32, target.1 as f32);
                assert!(a.x >= -0.01 && a.y >= -0.01, "{ax},{ay} at {target:?}: {a:?}");
                assert!(b.x <= w + 0.01 && b.y <= h + 0.01, "{ax},{ay} at {target:?}: {b:?}");
                let s = l.safe.expand(0.01);
                let fits =
                    l.envelope.width() * l.scale <= l.safe.width() && l.envelope.height() * l.scale <= l.safe.height();
                assert!(
                    !fits || (s.contains(a) && s.contains(b)),
                    "inside the safe zone at {target:?}"
                );
            }
        }
    }

    #[test]
    fn gears_decode() {
        assert_eq!(Gear::from_raw(0).label(), "R");
        assert_eq!(Gear::from_raw(4).label(), "4");
        assert_eq!(Gear::from_raw(10).label(), "10");
        assert_eq!(Gear::from_raw(11).label(), "N");
    }

    #[test]
    fn signals_decode_and_smooth() {
        let mut s = SignalSmoother::new();
        let data = FH6TelemetryData {
            is_race_on: 1,
            engine_max_rpm: 9000.0,
            current_engine_rpm: 4500.0,
            speed_ms: 20.0,
            gear: 3,
            accel: 255,
            ..Default::default()
        };
        let cfg = AppConfig::default();
        let sig = s.update(&data, &cfg, &Tokens::default(), 1.0 / 60.0);
        assert!(sig.race_on);
        assert!((sig.rpm_fraction - 0.5).abs() < 1e-5);
        assert_eq!(sig.gear, Gear::Forward(3));
        assert!((sig.throttle - 1.0).abs() < 1e-5);
        assert!(sig.speed > 40.0);
    }

    #[test]
    fn signals_carry_the_speed_and_power_units_separately() {
        let data = FH6TelemetryData {
            speed_ms: 10.0,
            ..Default::default()
        };
        let cfg = AppConfig {
            speed_unit: SpeedUnit::Kmh,
            power_unit: PowerUnit::Hp,
            ..AppConfig::default()
        };
        let sig = SignalSmoother::new().update(&data, &cfg, &Tokens::default(), 0.016);
        assert_eq!((sig.unit, sig.power_unit), (SpeedUnit::Kmh, PowerUnit::Hp));
        assert!((sig.speed - 36.0).abs() < 0.1, "{}", sig.speed);
    }

    #[test]
    fn shift_point_follows_the_osd_setting() {
        let data = FH6TelemetryData {
            engine_max_rpm: 9000.0,
            current_engine_rpm: 4500.0,
            ..Default::default()
        };
        let t = Tokens::default();
        let mut cfg = AppConfig::default();
        let tokens_rpm = SignalSmoother::new().update(&data, &cfg, &t, 0.016).shift_rpm;
        assert!((tokens_rpm - 9000.0 * t.rev_stages.shift_pct).abs() < 1e-2);
        cfg.shift_point_pct = Some(0.90);
        let osd_rpm = SignalSmoother::new().update(&data, &cfg, &t, 0.016).shift_rpm;
        assert!((osd_rpm - 8100.0).abs() < 1e-2);
        cfg.shift_point_pct = Some(0.10);
        let clamped = SignalSmoother::new().update(&data, &cfg, &t, 0.016).shift_rpm;
        assert!((clamped - 7200.0).abs() < 1e-2, "clamped to 80%");
    }

    fn packet(rpm: f32, max: f32) -> FH6TelemetryData {
        FH6TelemetryData {
            is_race_on: 1,
            engine_max_rpm: max,
            current_engine_rpm: rpm,
            ..Default::default()
        }
    }

    #[test]
    fn default_shift_point_is_unchanged_and_the_03_state_is_on_the_limiter() {
        let t = Tokens::default();
        let cfg = AppConfig::default();
        let mut s = SignalSmoother::new();
        let sig = s.update(&packet(8680.0, 8700.0), &cfg, &t, 1.0 / 60.0);
        // Bit for bit what the smoother gave before the limiter signal existed.
        let before = 8700.0_f32 * finite_or(t.rev_stages.shift_pct, 0.97).clamp(0.5, 1.0);
        assert_eq!(sig.shift_rpm.to_bits(), before.to_bits());
        assert_eq!(sig.limiter_rpm, 8700.0);
        assert!(sig.on_limiter, "8,680 of 8,700 is on the limiter (risk 5)");
        assert!(sig.shift_fraction >= 1.0);
    }

    #[test]
    fn the_limiter_latch_holds_through_the_bounce_and_releases_below_its_exit() {
        let t = Tokens::default();
        let cfg = AppConfig::default();
        let mut s = SignalSmoother::new();
        let mut on = |rpm: f32| s.update(&packet(rpm, 8700.0), &cfg, &t, 1.0 / 60.0).on_limiter;
        assert!(!on(8560.0), "under 0.985 x 8,700 = 8,569.5 it is not on yet");
        assert!(on(8570.0));
        for rpm in [8690.0, 8640.0, 8500.0, 8690.0, 8483.0] {
            assert!(on(rpm), "{rpm} is inside the bounce band");
        }
        assert!(!on(8482.0), "under 0.975 x 8,700 = 8,482.5 it releases");
        assert!(!on(8560.0), "and needs the entry threshold again");
    }

    /// The limiter state and the limiter look of each frame of `rpms` in `gear`, at `hz`.
    fn limiter_frames(s: &mut SignalSmoother, gear: u8, rpms: &[f32], hz: f32) -> Vec<(bool, bool)> {
        let (t, cfg) = (Tokens::default(), AppConfig::default());
        rpms.iter()
            .map(|&rpm| {
                let data = FH6TelemetryData {
                    gear,
                    ..packet(rpm, 8700.0)
                };
                let sig = s.update(&data, &cfg, &t, 1.0 / hz);
                (sig.on_limiter, sig.limiter_held)
            })
            .collect()
    }

    #[test]
    fn the_limiter_look_holds_through_a_deep_bounce() {
        // RL13's note: a cut that drops 3% (or more), eight times a second. The limiter state goes
        // on and off with it, and a part keyed on that would flash; the look must not drop once.
        for (hz, drop) in [(60.0_f32, 0.03_f32), (60.0, 0.05), (120.0, 0.03), (144.0, 0.08)] {
            let rpms: Vec<f32> = (0..(2.0 * hz) as usize)
                .map(|i| {
                    let cut = (i as f32 / hz * 8.0).fract() >= 0.4;
                    8690.0 * if cut { 1.0 - drop } else { 1.0 }
                })
                .collect();
            let frames = limiter_frames(&mut SignalSmoother::new(), 4, &rpms, hz);
            let switches = frames.windows(2).filter(|w| w[0].0 != w[1].0).count();
            assert!(switches >= 28, "{hz} Hz, {drop}: the state switches {switches} times");
            assert!(frames.iter().all(|f| f.1), "{hz} Hz, {drop}: the look dropped");
        }
    }

    #[test]
    fn the_limiter_look_ends_half_a_second_after_the_last_limiter_frame() {
        for hz in [60.0_f32, 120.0, 144.0] {
            let mut s = SignalSmoother::new();
            assert_eq!(limiter_frames(&mut s, 4, &[8690.0], hz), [(true, true)]);
            // A lift that stays within a bounce of the limiter.
            let after = limiter_frames(&mut s, 4, &vec![7900.0; hz as usize], hz);
            assert!(after.iter().all(|f| !f.0));
            let held = after.iter().take_while(|f| f.1).count() as f32 / hz;
            assert!((held - LIMITER_HOLD_S).abs() <= 2.0 / hz, "{hz} Hz: held {held} s");
            assert!(!after[after.len() - 1].1, "{hz} Hz: and it stays off");
        }
    }

    #[test]
    fn only_the_strobe_leaves_the_limiter_with_a_bounce() {
        // A 5% bounce, eight times a second: the strobe's light goes with the limiter state, the
        // breath and the steady light run through it.
        let (t, cfg) = (Tokens::default(), AppConfig::default());
        let mut s = SignalSmoother::new();
        for i in 0..120 {
            let cut = (i as f32 / 60.0 * 8.0).fract() >= 0.4;
            let rpm = 8690.0 * if cut { 0.95 } else { 1.0 };
            let data = FH6TelemetryData {
                gear: 4,
                ..packet(rpm, 8700.0)
            };
            let sig = s.update(&data, &cfg, &t, 1.0 / 60.0);
            assert_eq!(sig.limiter_light_on(LimiterStyle::Strobe), sig.on_limiter, "frame {i}");
            assert_eq!(sig.on_limiter, !cut, "frame {i}");
            assert!(sig.limiter_light_on(LimiterStyle::Breath), "frame {i}");
            assert!(sig.limiter_light_on(LimiterStyle::Steady), "frame {i}");
        }
        assert!(!Signals::default().limiter_light_on(LimiterStyle::Steady));
    }

    /// One 60 Hz frame at `rpm` in `gear`, on a car with its limiter at 8,700.
    fn at(s: &mut SignalSmoother, gear: u8, rpm: f32) -> Signals {
        let data = FH6TelemetryData {
            gear,
            ..packet(rpm, 8700.0)
        };
        s.update(&data, &AppConfig::default(), &Tokens::default(), 1.0 / 60.0)
    }

    #[test]
    fn light_that_shows_the_revs_stays_at_the_peak_of_a_bounce() {
        let mut s = SignalSmoother::new();
        // Under the limiter the light shows the revs as they are.
        assert_eq!(at(&mut s, 4, 8000.0).light_rpm(), 8000.0);
        let mut peak = 0.0_f32;
        for i in 0..60 {
            let cut = (i as f32 / 60.0 * 8.0).fract() >= 0.4;
            let rpm = if cut { 8000.0 } else { 8600.0 + i as f32 };
            let sig = at(&mut s, 4, rpm);
            peak = peak.max(rpm);
            assert_eq!((sig.rpm, sig.light_rpm()), (rpm, peak), "frame {i}");
        }
        // Lifting: the light goes with the revs on the frame that ends the look.
        let sig = at(&mut s, 4, 7700.0);
        assert_eq!((sig.limiter_held, sig.light_rpm()), (false, 7700.0));
        // A gear change made on the limiter: the light falls with the revs, although the limiter
        // state is still on for a moment.
        at(&mut s, 4, 8690.0);
        let sig = at(&mut s, 5, 8600.0);
        assert_eq!((sig.limiter_held, sig.light_rpm()), (true, 8600.0));
    }

    #[test]
    fn the_shift_look_stays_through_a_bounce_and_goes_when_the_driver_lifts() {
        let mut s = SignalSmoother::new();
        // Under the limiter nothing holds, past the shift point or not.
        assert!(!at(&mut s, 4, 8000.0).shift_look_holds());
        for i in 0..60 {
            let cut = (i as f32 / 60.0 * 8.0).fract() >= 0.4;
            let sig = at(&mut s, 4, 8690.0 * if cut { 0.92 } else { 1.0 });
            assert!(sig.shift_look_holds(), "frame {i}");
        }
        // Lifting: the revs fall through the bounce's depth, long before the half second is over.
        let sig = at(&mut s, 4, 0.89 * 8700.0);
        assert!(!sig.limiter_held && !sig.shift_look_holds());
        // No gear left to shift to: the limiter look holds, the shift look never shows.
        let top = Signals {
            no_shift_cue: true,
            ..at(&mut s, 4, 8690.0)
        };
        assert!(top.limiter_held && !top.shift_look_holds());
    }

    #[test]
    fn a_gear_change_ends_the_limiter_look_at_once() {
        let mut s = SignalSmoother::new();
        limiter_frames(&mut s, 4, &[8690.0; 20], 60.0);
        // The revs already dropped: gone on the first frame in the new gear.
        assert_eq!(limiter_frames(&mut s, 5, &[7600.0], 60.0), [(false, false)]);
        // The revs still up in the new gear: the state is still on, but it starts no new hold.
        let mut s = SignalSmoother::new();
        limiter_frames(&mut s, 4, &[8690.0; 20], 60.0);
        assert_eq!(
            limiter_frames(&mut s, 5, &[8600.0, 8500.0, 8200.0, 7600.0], 60.0),
            [(true, true), (true, true), (false, false), (false, false)]
        );
        // The next time this gear reaches the limiter, the hold is back.
        assert_eq!(
            limiter_frames(&mut s, 5, &[8690.0, 8265.0], 60.0),
            [(true, true), (false, true)]
        );
    }

    #[test]
    fn the_limiter_look_ends_on_the_frame_the_revs_leave_the_bounce() {
        // 9.5% under the limiter is still a bounce; 10.5% is a lift, and 3,000 rpm a rewind or a
        // restart from the limiter.
        for (rpm, held) in [(0.905 * 8700.0, true), (0.895 * 8700.0, false), (3000.0, false)] {
            let mut s = SignalSmoother::new();
            limiter_frames(&mut s, 4, &[8690.0; 20], 60.0);
            assert_eq!(limiter_frames(&mut s, 4, &[rpm], 60.0), [(false, held)], "{rpm}");
        }
    }

    #[test]
    fn the_limiter_look_covers_the_limiter_state_with_hostile_steps() {
        let mut hold = LimiterHold::default();
        for (i, dt) in [f32::NAN, f32::INFINITY, -1.0, 0.0, 1e9, 0.016]
            .into_iter()
            .cycle()
            .take(600)
            .enumerate()
        {
            let on = i % 7 < 3;
            let held = hold.update(on, i % 11 == 0, dt);
            assert!(held || !on, "frame {i}");
        }
        // Never on without a limiter.
        let (t, cfg) = (Tokens::default(), AppConfig::default());
        let mut s = SignalSmoother::new();
        for max in [0.0, 1.0, 900.0, f32::NAN] {
            assert!(
                !s.update(&packet(5000.0, max), &cfg, &t, 1.0 / 60.0).limiter_held,
                "max {max}"
            );
        }
    }

    #[test]
    fn no_limiter_state_without_a_limiter() {
        let t = Tokens::default();
        let cfg = AppConfig::default();
        let mut s = SignalSmoother::new();
        for max in [0.0, 1.0, 900.0, f32::NAN] {
            let sig = s.update(&packet(5000.0, max), &cfg, &t, 1.0 / 60.0);
            assert!(!sig.on_limiter, "max {max}");
        }
    }

    #[test]
    fn the_limiter_implies_the_shift_at_every_osd_point_and_limiter() {
        // RL6 at OSD 0.80, 0.97 and 1.00, and RL15's limiters.
        let t = Tokens::default();
        for pct in [None, Some(0.80), Some(0.97), Some(0.985), Some(0.99), Some(1.00)] {
            let cfg = AppConfig {
                shift_point_pct: pct,
                ..AppConfig::default()
            };
            for max in [4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12000.0, 18000.0, 21000.0] {
                let mut s = SignalSmoother::new();
                let mut first_shift = None;
                let mut first_limiter = None;
                // A slow climb to the cut, 1 rpm a frame from 70% of the limiter.
                let start = (0.7 * max) as u32;
                for (frame, rpm) in (start..=max as u32).enumerate() {
                    let sig = s.update(&packet(rpm as f32, max), &cfg, &t, 1.0 / 60.0);
                    assert!(sig.shift_rpm <= LIMITER_IN_PCT * max + 1e-3, "{pct:?} {max}");
                    assert!(sig.shift_rpm < max, "never past the limiter: {pct:?} {max}");
                    if sig.on_limiter {
                        assert!(sig.rpm >= sig.shift_rpm, "limiter implies shift: {pct:?} {max} {rpm}");
                        first_limiter.get_or_insert(frame);
                    }
                    if sig.shift_fraction >= 1.0 {
                        first_shift.get_or_insert(frame);
                    }
                }
                let (shift, limiter) = (first_shift, first_limiter);
                assert!(shift.is_some() && limiter.is_some(), "{pct:?} {max}");
                assert!(
                    shift <= limiter,
                    "the shift never comes after the limiter: {pct:?} {max}"
                );
            }
        }
    }

    #[test]
    fn holding_between_the_shift_point_and_the_limiter_never_shows_the_limiter() {
        // RL7: 2 s between shift_rpm and the limiter's entry is the shift state only.
        let t = Tokens::default();
        let cfg = AppConfig::default();
        let mut s = SignalSmoother::new();
        for i in 0..120 {
            let rpm = if i % 2 == 0 { 8450.0 } else { 8560.0 };
            let sig = s.update(&packet(rpm, 8700.0), &cfg, &t, 1.0 / 60.0);
            assert!(sig.shift_fraction >= 1.0 && !sig.on_limiter, "frame {i}");
        }
    }

    // --- Car-aware revs (rev-limiter spec 5.5; fh6_core::shift_learn) ---------------------------

    use fh6_core::shift_learn::{LearnedRevs, RevOverrides};

    fn geared(rpm: f32, max: f32, gear: u8, ordinal: i32) -> FH6TelemetryData {
        FH6TelemetryData {
            gear,
            car_ordinal: ordinal,
            ..packet(rpm, max)
        }
    }

    fn learned(ordinal: i32, cut: f32, shifts: &[f32], top: u8) -> LearnedRevs {
        let mut shift_rpm = [0.0; 10];
        for (slot, s) in shift_rpm.iter_mut().zip(shifts) {
            *slot = *s;
        }
        LearnedRevs {
            car_ordinal: ordinal,
            cut_rpm: cut,
            shift_rpm,
            max_gear_seen: top.max(shifts.len() as u8),
            top_gear: top,
            ..LearnedRevs::default()
        }
    }

    #[test]
    fn nothing_known_gives_todays_signals_bit_for_bit() {
        let t = Tokens::default();
        for pct in [None, Some(0.80), Some(0.97), Some(1.0)] {
            let cfg = AppConfig {
                shift_point_pct: pct,
                ..AppConfig::default()
            };
            for max in [0.0, 500.0, 4500.0, 7050.0, 8700.0, 12000.0, 18000.0, 21000.0, f32::NAN] {
                let (mut a, mut b) = (SignalSmoother::new(), SignalSmoother::new());
                for i in 0..200u32 {
                    let rpm = i as f32 * 0.006 * max;
                    let p = geared(rpm, max, (i / 40 + 1) as u8, 4122);
                    let x = a.update(&p, &cfg, &t, 1.0 / 60.0);
                    let y = b.update_with_revs(&p, &cfg, &t, &CarRevs::default(), 1.0 / 60.0);
                    assert_eq!(x, y, "{pct:?} {max} {i}");
                    assert_eq!(x.shift_rpm.to_bits(), y.shift_rpm.to_bits());
                    let want = if pct.is_some() {
                        ShiftSource::Manual
                    } else {
                        ShiftSource::Fallback
                    };
                    assert_eq!(x.shift_source, want);
                    assert!(!x.top_gear && !x.no_shift_cue);
                }
            }
        }
    }

    #[test]
    fn the_chain_runs_profile_then_manual_then_learned_then_limiter_then_fallback() {
        let t = Tokens::default();
        let auto = AppConfig::default();
        let manual = AppConfig {
            shift_point_pct: Some(0.90),
            ..AppConfig::default()
        };
        let car = 3650;
        let l = learned(car, 10_000.0, &[9_600.0, 9_700.0], 0);
        let shift = |revs: &CarRevs, cfg: &AppConfig, gear: u8| {
            let sig =
                SignalSmoother::new().update_with_revs(&geared(3000.0, 11_000.0, gear, car), cfg, &t, revs, 0.016);
            (sig.shift_rpm, sig.shift_source, sig.limiter_rpm)
        };
        // Learned point for gear 1; limiter-only for gear 3: 0.99 x the learned cut, held one
        // steady window (120 rpm) under the limiter's "in" point (0.985 x), so the cue is lit
        // whenever the limiter state is (RL6) and the steady shift state shows first (RL5).
        let revs = CarRevs {
            car_ordinal: car,
            learned: l,
            ..CarRevs::default()
        };
        assert_eq!(shift(&revs, &auto, 1), (9_600.0, ShiftSource::Learned, 10_000.0));
        assert_eq!(
            shift(&revs, &auto, 3),
            (
                (LIMITER_IN_PCT.min(LIMITER_ONLY_PCT) * 10_000.0 - AUTO_SHIFT_WINDOW_RPM),
                ShiftSource::LimiterOnly,
                10_000.0
            )
        );
        // The global OSD point beats the learned one, as a fraction of the learned cut.
        assert_eq!(
            shift(&revs, &manual, 1),
            (effective_shift_rpm(10_000.0, 0.90), ShiftSource::Manual, 10_000.0)
        );
        // The profile beats both: by-gear, then one point, then its own fraction.
        let mut o = RevOverrides {
            shift_point_pct: Some(0.85),
            ..RevOverrides::default()
        };
        let with = |o: RevOverrides| CarRevs { overrides: o, ..revs };
        assert_eq!(
            shift(&with(o), &manual, 1),
            (effective_shift_rpm(10_000.0, 0.85), ShiftSource::Profile, 10_000.0)
        );
        o.shift_rpm = Some(9_200.0);
        assert_eq!(shift(&with(o), &manual, 1), (9_200.0, ShiftSource::Profile, 10_000.0));
        o.shift_rpm_by_gear[1] = 9_400.0;
        assert_eq!(shift(&with(o), &manual, 2), (9_400.0, ShiftSource::Profile, 10_000.0));
        assert_eq!(shift(&with(o), &manual, 1), (9_200.0, ShiftSource::Profile, 10_000.0));
        // The profile's limiter beats the learned cut, and no point sits above its entry.
        o.limiter_rpm = Some(9_000.0);
        assert_eq!(
            shift(&with(o), &manual, 2),
            (LIMITER_IN_PCT * 9_000.0, ShiftSource::Profile, 9_000.0)
        );
        // Another car's learned table is not used.
        let other = CarRevs::resolve(None, &l, 4122);
        assert_eq!(other.learned, LearnedRevs::default());
    }

    #[test]
    fn a_profile_limiter_moves_the_limiter_state() {
        let t = Tokens::default();
        let cfg = AppConfig::default();
        let revs = CarRevs {
            car_ordinal: 1001,
            overrides: RevOverrides {
                limiter_rpm: Some(7_400.0),
                ..RevOverrides::default()
            },
            ..CarRevs::default()
        };
        let mut s = SignalSmoother::new();
        let sig = s.update_with_revs(&geared(7_300.0, 8_000.0, 3, 1001), &cfg, &t, &revs, 0.016);
        assert_eq!(sig.limiter_rpm, 7_400.0);
        assert!(sig.on_limiter, "7,300 is past 0.985 x 7,400");
        assert_eq!(sig.max_rpm, 8_000.0, "the scale top stays EngineMaxRpm");
        assert!(sig.shift_rpm <= LIMITER_IN_PCT * 7_400.0);
        // Without the profile the same packet is not on the limiter.
        let plain = SignalSmoother::new().update(&geared(7_300.0, 8_000.0, 3, 1001), &cfg, &t, 0.016);
        assert!(!plain.on_limiter);
    }

    #[test]
    fn rl17_top_gear_and_no_shift_cue() {
        let t = Tokens::default();
        let cfg = AppConfig::default();
        let flags = |revs: &CarRevs, gear: u8| {
            let sig = SignalSmoother::new().update_with_revs(&geared(5_000.0, 8_000.0, gear, 7), &cfg, &t, revs, 0.016);
            (sig.top_gear, sig.no_shift_cue)
        };
        let by_count = CarRevs {
            car_ordinal: 7,
            overrides: RevOverrides {
                gear_count: Some(6),
                ..RevOverrides::default()
            },
            ..CarRevs::default()
        };
        assert_eq!(flags(&by_count, 5), (false, false));
        assert_eq!(flags(&by_count, 6), (true, true));
        assert_eq!(flags(&by_count, 11), (false, false), "neutral is no gear");
        let learned_top = CarRevs {
            car_ordinal: 7,
            learned: learned(7, 7_800.0, &[], 7),
            ..CarRevs::default()
        };
        assert_eq!(flags(&learned_top, 6), (false, false));
        assert_eq!(flags(&learned_top, 7), (true, true));
        let ev = CarRevs {
            car_ordinal: 7,
            overrides: RevOverrides {
                no_shift_cue: true,
                ..RevOverrides::default()
            },
            ..CarRevs::default()
        };
        assert_eq!(flags(&ev, 1), (false, true));
    }

    #[test]
    fn new_revs_wait_for_a_gear_change_or_low_rpm() {
        let t = Tokens::default();
        let cfg = AppConfig::default();
        let car = 3781;
        let none = CarRevs {
            car_ordinal: car,
            ..CarRevs::default()
        };
        let learnt = CarRevs {
            car_ordinal: car,
            learned: learned(car, 9_000.0, &[8_600.0, 8_600.0, 8_600.0], 0),
            ..CarRevs::default()
        };
        let mut s = SignalSmoother::new();
        let step = |s: &mut SignalSmoother, rpm: f32, gear: u8, revs: &CarRevs| {
            s.update_with_revs(&geared(rpm, 9_000.0, gear, car), &cfg, &t, revs, 0.016)
        };
        let before = step(&mut s, 8_000.0, 2, &none).shift_rpm;
        // Mid-pull in the same gear: the learned table arrives but the mark stays.
        assert_eq!(step(&mut s, 8_100.0, 2, &learnt).shift_rpm, before);
        assert_eq!(step(&mut s, 8_200.0, 2, &learnt).shift_source, ShiftSource::Fallback);
        // The upshift takes it.
        let after = step(&mut s, 6_000.0, 3, &learnt);
        assert_eq!((after.shift_rpm, after.shift_source), (8_600.0, ShiftSource::Learned));
        // Or, in the same gear, dropping under the first stage takes it.
        let mut s = SignalSmoother::new();
        step(&mut s, 8_000.0, 2, &none);
        let low = step(&mut s, 3_000.0, 2, &learnt);
        assert_eq!(low.shift_source, ShiftSource::Learned);
    }

    #[test]
    fn new_revs_show_at_once_when_nobody_is_driving() {
        // The OSD's live view (race off): a change in the Revs rows shows on the next frame.
        let (t, cfg, car) = (Tokens::default(), AppConfig::default(), 3667);
        let revs = |limiter: f32| CarRevs {
            car_ordinal: car,
            overrides: RevOverrides {
                limiter_rpm: Some(limiter),
                ..RevOverrides::default()
            },
            ..CarRevs::default()
        };
        let frame = |race_on: i32| FH6TelemetryData {
            is_race_on: race_on,
            ..geared(8_000.0, 9_000.0, 3, car)
        };
        for (race_on, limiter_rpm) in [(0, 7_800.0), (1, 9_000.0)] {
            let mut s = SignalSmoother::new();
            s.update_with_revs(&frame(race_on), &cfg, &t, &revs(9_000.0), 0.016);
            let next = s.update_with_revs(&frame(race_on), &cfg, &t, &revs(7_800.0), 0.016);
            assert_eq!(
                next.limiter_rpm, limiter_rpm,
                "race flag {race_on}, same gear, high revs"
            );
        }
    }

    #[test]
    fn rl6_rl15_the_limiter_implies_the_shift_at_every_car_limiter() {
        let t = Tokens::default();
        for limiter in [
            4_500.0, 7_000.0, 7_050.0, 8_700.0, 9_500.0, 12_000.0, 18_000.0, 24_000.0,
        ] {
            for o in [
                RevOverrides {
                    limiter_rpm: Some(limiter),
                    ..RevOverrides::default()
                },
                RevOverrides {
                    limiter_rpm: Some(limiter),
                    shift_rpm: Some(limiter * 1.2),
                    ..RevOverrides::default()
                },
            ] {
                let revs = CarRevs {
                    car_ordinal: 9,
                    overrides: o,
                    ..CarRevs::default()
                };
                let mut s = SignalSmoother::new();
                let mut shift_seen = false;
                for i in 0..2_000u32 {
                    let rpm = limiter * (0.7 + 0.3 * i as f32 / 2_000.0);
                    let sig = s.update_with_revs(&geared(rpm, 8_000.0, 3, 9), &AppConfig::default(), &t, &revs, 0.016);
                    assert!(sig.shift_rpm <= LIMITER_IN_PCT * limiter + 1e-3, "{limiter}");
                    shift_seen |= sig.rpm >= sig.shift_rpm;
                    if sig.on_limiter {
                        assert!(shift_seen, "{limiter}: limiter before shift");
                    }
                }
            }
        }
    }

    #[test]
    fn rl5_an_automatic_shift_point_keeps_a_steady_window_before_the_limiter() {
        // Adoption audit risk 1: 0.99 x a learned cut, or a learned gear with no crossing, used to
        // be clamped onto the limiter's entry itself, so the shift and limiter states came on the
        // same frame. A learned or limiter-only point now sits one window under that entry.
        let t = Tokens::default();
        let cfg = AppConfig::default();
        for cut in [4_500.0, 7_200.0, 9_000.0, 18_000.0] {
            let display_gap = 1.08 * cut;
            for revs in [
                CarRevs {
                    car_ordinal: 5,
                    learned: learned(5, cut, &[], 0),
                    ..CarRevs::default()
                },
                CarRevs {
                    car_ordinal: 5,
                    learned: learned(5, cut, &[0.99 * cut, 0.99 * cut, 0.99 * cut], 0),
                    ..CarRevs::default()
                },
            ] {
                let mut s = SignalSmoother::new();
                let (mut shift_frame, mut limiter_frame) = (None, None);
                for i in 0..3_000u32 {
                    let rpm = cut * (0.8 + 0.2 * i as f32 / 3_000.0);
                    let sig = s.update_with_revs(&geared(rpm, display_gap, 2, 5), &cfg, &t, &revs, 0.016);
                    assert!(
                        sig.shift_rpm <= LIMITER_IN_PCT * cut - AUTO_SHIFT_WINDOW_RPM + 1e-3,
                        "{cut}: {} {:?}",
                        sig.shift_rpm,
                        sig.shift_source
                    );
                    if sig.rpm >= sig.shift_rpm {
                        shift_frame.get_or_insert(i);
                    }
                    if sig.on_limiter {
                        limiter_frame.get_or_insert(i);
                    }
                }
                let (shift, limiter) = (shift_frame.unwrap_or(u32::MAX), limiter_frame.unwrap_or(0));
                assert!(
                    shift < limiter,
                    "{cut}: a steady shift window exists ({shift} < {limiter})"
                );
            }
        }
        // A driver's own point and the fallback are unchanged.
        let profile = CarRevs {
            car_ordinal: 5,
            overrides: RevOverrides {
                limiter_rpm: Some(9_000.0),
                shift_rpm: Some(8_900.0),
                ..RevOverrides::default()
            },
            ..CarRevs::default()
        };
        let sig = SignalSmoother::new().update_with_revs(&geared(3_000.0, 9_000.0, 2, 5), &cfg, &t, &profile, 0.016);
        assert_eq!(
            (sig.shift_rpm, sig.shift_source),
            (LIMITER_IN_PCT * 9_000.0, ShiftSource::Profile)
        );
        let plain = SignalSmoother::new().update(&geared(3_000.0, 8_700.0, 2, 5), &cfg, &t, 0.016);
        assert_eq!(plain.shift_rpm, effective_shift_rpm(8_700.0, 0.97));
        assert!(auto_shift_cap(0.0) > 1e30 && auto_shift_cap(f32::NAN) > 1e30);
    }
}
