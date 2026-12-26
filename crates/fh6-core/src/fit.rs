//! Cockpit fit: the scrim's parameters and each view's cluster placement, resolved from
//! [`AppConfig`] (after any per-car profile overlay, see [`crate::profiles`]).
//!
//! Every length is in 4K reference pixels. The scrim is authored in the cluster's local space
//! (around the anchor, at user scale 1.0), so it moves and scales with the cluster height and
//! scale, as `docs/design/SCRIM_FIT.md` §4 asks.
use crate::config::{AppConfig, SafeZone, ScrimStyle, HEIGHT_OFFSET_MAX_PX};
use crate::stencil::{Stencil, DEFAULT_MARGIN, MARGIN_MAX};

/// Smallest and largest effective user scale of a kit cluster.
pub const USER_SCALE_MIN: f32 = 0.70;
/// See [`USER_SCALE_MIN`].
pub const USER_SCALE_MAX: f32 = 1.40;

/// Dome semi-axis a (half width) at width scale 1.0 (SCRIM_FIT §2).
pub const DOME_SEMI_A: f32 = 640.0;
/// Dome semi-axis b (half height) at height scale 1.0.
pub const DOME_SEMI_B: f32 = 470.0;
/// Dome centre relative to the cluster anchor: 75 px above it.
pub const DOME_CENTER_DY: f32 = -75.0;
/// Side feather as a multiple of the top feather (120 / 96).
pub const FEATHER_SIDE_RATIO: f32 = 1.25;
/// Bottom-corner feather as a multiple of the top feather (140 / 96).
pub const FEATHER_BOTTOM_RATIO: f32 = 140.0 / 96.0;
/// The column void starts this far below the anchor (just under the cockpit envelope, +240).
pub const COLUMN_VOID_TOP_DY: f32 = 300.0;
/// Softness of the column void's edge (px).
pub const COLUMN_VOID_FEATHER: f32 = 24.0;

/// The middle of the 4K reference screen, which the cabin slides toward as the view widens.
pub const SCREEN_CENTRE: (f32, f32) = (1920.0, 1080.0);
/// Where the cockpit cluster's anchor stands until the driver moves it (the config's default).
pub const COCKPIT_ANCHOR: (f32, f32) = (1920.0, 1835.0);
/// The game's driver camera widens its field of view with speed: `SpeedMPH` to `FOV` in the
/// `DriverCam` block of `data/CameraPhysics.xml`, unsprung. The curve is (mph, share of
/// [`SPEED_FOV_DEG`]).
pub const SPEED_FOV_CURVE: [(f32, f32); 3] = [(20.0, 0.0), (100.0, 0.7), (200.0, 1.0)];
/// The degrees the speed layer adds at the end of its curve.
pub const SPEED_FOV_DEG: f32 = 4.4;
/// The speed layer's input clamp (mph).
pub const SPEED_FOV_MAX_MPH: f32 = 261.0;
/// The degrees the same block always adds (`ConstantOne` to `FOV`).
pub const CONSTANT_FOV_DEG: f32 = 0.8;

/// How much smaller the cabin looks at `mph` than parked (1 = the same), for a cockpit camera set
/// to `fov_deg`. The file does not say whether the curve holds or runs on past its last point, so
/// it runs on: the larger zoom covers both.
#[must_use]
pub fn speed_zoom(mph: f32, fov_deg: f32) -> f32 {
    let mph = finite_clamp(mph, 0.0, 0.0, SPEED_FOV_MAX_MPH);
    let [(m0, s0), (m1, s1), (m2, s2)] = SPEED_FOV_CURVE;
    let share = if mph <= m0 {
        return 1.0;
    } else if mph <= m1 {
        s0 + (s1 - s0) * (mph - m0) / (m1 - m0)
    } else {
        s1 + (s2 - s1) * (mph - m1) / (m2 - m1)
    };
    let rest = finite_clamp(fov_deg, 80.0, 40.0, 110.0) + CONSTANT_FOV_DEG;
    let half = |deg: f32| (0.5 * deg).to_radians().tan();
    half(rest) / half(rest + SPEED_FOV_DEG * share)
}

/// The camera view families the overlay places a cluster in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum FitView {
    /// Wheel-less cockpit `[3]`: cockpit cluster plus the dome scrim.
    #[default]
    Cockpit,
    /// Hood `[4]`: hood cluster, scrim forced to 0.
    Hood,
    /// Chase cameras: optional floating HUD, no scrim.
    Chase,
}

impl FitView {
    /// The view for a camera ring index (3 cockpit, 4 hood, others chase).
    #[must_use]
    pub fn from_camera_index(index: i32) -> Self {
        match index {
            3 => Self::Cockpit,
            4 => Self::Hood,
            _ => Self::Chase,
        }
    }
}

/// The scrim, resolved and clamped. Lengths in local units (4K px at user scale 1.0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrimFit {
    /// Core opacity 0..=1 (`OemDashOpaquePct / 100`); 0 in hood and chase.
    pub opacity: f32,
    /// What is drawn: the dome, a plate of carbon or black, or nothing (`OemDashStyle`). Never
    /// [`ScrimStyle::ClusterOwn`]: `fh6_clusters::binnacle::Placed::scrim` puts the cluster's own in,
    /// and until then it is [`ScrimStyle::PLAIN`].
    pub style: ScrimStyle,
    /// Dome centre in cluster local units (origin = the drawn cluster origin, i.e. the anchor
    /// raised by the height offset). The cockpit height offset is added back so the dome stays
    /// on the anchor while the cluster moves.
    pub center: (f32, f32),
    /// Semi-axes (a, b).
    pub semi_axes: (f32, f32),
    /// Superellipse exponent of the upper half (2 round … 4 flat crown).
    pub exponent_top: f32,
    /// Superellipse exponent of the lower half (2 round … 4 square corners).
    pub exponent_bottom: f32,
    /// Feather at the top, the sides and the bottom corners.
    pub feather: (f32, f32, f32),
    /// Column void half width (0 = none).
    pub void_half_width: f32,
    /// Top of the column void in the same local units (also pinned to the anchor).
    pub void_top: f32,
    /// Softness of the void edge.
    pub void_feather: f32,
    /// Scrim v3: the plate's outline, over the car's learned dials or, for a car with no fit, over
    /// every place they can be ([`Stencil::unfitted_board`]), with the margin and the nudge
    /// applied, in 4K reference screen px. It stays on the factory binnacle: it does not follow
    /// the cluster's anchor, height or scale.
    pub stencil: Stencil,
    /// The outline is this car's own, learned from its dials; false on the board for a car with no
    /// fit.
    pub learned: bool,
    /// How far the outline keeps from the dials (`OemGaugeMarginPx`).
    pub margin: f32,
    /// The cowl's luminance next to the dials (linear; 0 = not sampled).
    pub cowl_luma: f32,
    /// Core alpha of the wheel-void pool behind the cluster (0..=1; 0 in hood and chase).
    pub pool: f32,
    /// Where the cockpit cluster's local origin sits on the 4K reference screen (the anchor raised
    /// by the height offset), and its user scale: the plate, fixed on the screen, is drawn in the
    /// cluster's local space through these ([`ScrimFit::to_local`]), so it follows the cluster
    /// wherever the OSD moves it.
    pub cluster_origin: (f32, f32),
    /// See [`ScrimFit::cluster_origin`].
    pub cluster_scale: f32,
}

impl ScrimFit {
    /// The scrim for `view` from `cfg`. Hood and chase get opacity 0 (SCRIM_FIT §4).
    #[must_use]
    pub fn from_config(cfg: &AppConfig, view: FitView) -> Self {
        let opacity = match view {
            FitView::Cockpit => (cfg.oem_dash_opaque_pct.clamp(0, 100) as f32) / 100.0,
            FitView::Hood | FitView::Chase => 0.0,
        };
        let ((w, h), nudge) = plate_nudge(cfg);
        let feather = finite_clamp(cfg.oem_dash_feather_px, 96.0, 8.0, 240.0);
        let void_w = finite_clamp(cfg.oem_dash_column_void_px, 220.0, 0.0, 600.0);
        // The factory binnacle and the steering column do not move when the user raises or
        // lowers the cluster, so the dome and the void cancel the cockpit height offset: they
        // stay on the anchor (per-car anchor, dome offsets and scale still move them).
        let pin = match view {
            FitView::Cockpit => finite_clamp(
                cfg.cockpit_height_offset_px,
                0.0,
                -HEIGHT_OFFSET_MAX_PX,
                HEIGHT_OFFSET_MAX_PX,
            ),
            FitView::Hood | FitView::Chase => 0.0,
        };
        let cockpit = ViewPlacement::from_config(cfg, FitView::Cockpit);
        let dials = if cfg.oem_gauge_shapes.is_empty() {
            Stencil::unfitted_board()
        } else {
            cfg.oem_gauge_shapes
        };
        let margin = finite_clamp(cfg.oem_gauge_margin_px, DEFAULT_MARGIN, 0.0, MARGIN_MAX);
        // The dome's nudge rows move and size the plate as well (about the plate's centre).
        let stencil = dials.grown(margin).nudged((w, h), nudge);
        Self {
            opacity,
            style: cfg.oem_dash_style.or_own(ScrimStyle::PLAIN),
            center: (nudge.0, DOME_CENTER_DY + nudge.1 + pin),
            semi_axes: (DOME_SEMI_A * w, DOME_SEMI_B * h),
            exponent_top: exponent(cfg.oem_dash_top_arch),
            exponent_bottom: exponent(cfg.oem_dash_corner_softness),
            feather: (feather, feather * FEATHER_SIDE_RATIO, feather * FEATHER_BOTTOM_RATIO),
            void_half_width: void_w * 0.5,
            void_top: COLUMN_VOID_TOP_DY + pin,
            void_feather: COLUMN_VOID_FEATHER,
            stencil,
            learned: !cfg.oem_gauge_shapes.is_empty(),
            margin,
            cluster_origin: (
                cockpit.anchor.0,
                cockpit.anchor.1 - cockpit.height_offset_px * cockpit.scale,
            ),
            cluster_scale: cockpit.scale,
            cowl_luma: finite_clamp(cfg.oem_cowl_luma, 0.0, 0.0, 1.0),
            pool: match view {
                FitView::Cockpit => (cfg.void_pool_pct.clamp(0, 100) as f32) / 100.0,
                FitView::Hood | FitView::Chase => 0.0,
            },
        }
    }

    /// The same scrim, `dx` and `dy` local units further from the cluster's origin (y down), dome and
    /// plate alike. The factory binnacle does not move when a dash is drawn higher than the cockpit's
    /// own place, so a host that raises the dash moves its scrim down by as much.
    #[must_use]
    pub fn shifted(self, dx: f32, dy: f32) -> Self {
        let ((x, y), s) = (self.cluster_origin, self.cluster_scale);
        Self {
            center: (self.center.0 + dx, self.center.1 + dy),
            void_top: self.void_top + dy,
            cluster_origin: (x - dx * s, y - dy * s),
            ..self
        }
    }

    /// The fit at `mph`: the plate reaches from where the factory dials sit parked to where the
    /// game's wider view at speed puts them ([`speed_zoom`]), so none slides out from under it.
    /// Up to 20 mph nothing changes.
    #[must_use]
    pub fn at_speed(mut self, mph: f32, cfg: &AppConfig) -> Self {
        self.stencil = self
            .stencil
            .swept(SCREEN_CENTRE, speed_zoom(mph, cfg.wheel_less_cockpit_fov));
        self
    }

    /// The fit with room for a dash on its plate ([`crate::binnacle`]): the plate reaches round
    /// `around` (`(x0, y0, x1, y1)`, 4K reference px) and still covers the car's dials
    /// ([`Stencil::holding`]). A plate smaller than the dash on it looks like a mistake. The dome
    /// and off hold nothing.
    #[must_use]
    pub fn holding(mut self, around: (f32, f32, f32, f32)) -> Self {
        if self.style.is_plate() {
            self.stencil = self.stencil.holding(around);
        }
        self
    }

    /// A point on the 4K reference screen in the cockpit cluster's local units.
    #[must_use]
    pub fn to_local(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let s = self.cluster_scale.max(1e-3);
        ((x - self.cluster_origin.0) / s, (y - self.cluster_origin.1) / s)
    }

    /// Whether anything would be drawn.
    #[must_use]
    pub fn visible(&self) -> bool {
        self.opacity > 0.0 && self.style != ScrimStyle::Off
    }

    /// Signed distance to the core edge (negative inside), superellipse first-order estimate,
    /// before the column void. Mirrors `sd_dome` in `fh6-kit`'s `shape.wgsl`.
    #[must_use]
    pub fn dome_distance(&self, x: f32, y: f32) -> f32 {
        let (cx, cy) = self.center;
        let (a, b) = self.semi_axes;
        let n = if y < cy {
            self.exponent_top
        } else {
            self.exponent_bottom
        };
        let u = ((x - cx) / a).abs().max(1e-6);
        let v = ((y - cy) / b).abs().max(1e-6);
        let s = u.powf(n) + v.powf(n);
        let r = s.powf(1.0 / n);
        // ∇r = r^(1-n) · (u^(n-1)/a, v^(n-1)/b)
        let k = r.powf(1.0 - n);
        let gx = k * u.powf(n - 1.0) / a;
        let gy = k * v.powf(n - 1.0) / b;
        (r - 1.0) / (gx * gx + gy * gy).sqrt().max(1e-6)
    }

    /// The feather width that applies at a point (blend of top, side and bottom by direction).
    #[must_use]
    pub fn feather_at(&self, x: f32, y: f32) -> f32 {
        let (cx, cy) = self.center;
        let (a, b) = self.semi_axes;
        let dx = (x - cx) / a;
        let dy = (y - cy) / b;
        let len = (dx * dx + dy * dy).sqrt().max(1e-6);
        let (side_w, vert) = ((dx / len).abs(), dy / len);
        let (top, side, bottom) = self.feather;
        let vertical = if vert < 0.0 { top } else { bottom };
        side * side_w + vertical * (1.0 - side_w)
    }

    /// Signed distance to the column void (negative inside the void).
    #[must_use]
    pub fn void_distance(&self, x: f32, y: f32) -> f32 {
        let hw = self.void_half_width;
        if hw <= 0.0 {
            return f32::INFINITY;
        }
        let dx = x - self.center.0;
        let cap_y = self.void_top + hw;
        if y < cap_y {
            (dx * dx + (y - cap_y) * (y - cap_y)).sqrt() - hw
        } else {
            dx.abs() - hw
        }
    }

    /// Coverage 0..=1 at a local point (before `opacity`): 1 in the core, a smoothstep fall-off
    /// across the feather, cut by the column void. Mirrors the dome fill in `shape.wgsl`.
    #[must_use]
    pub fn coverage(&self, x: f32, y: f32) -> f32 {
        let d = self.dome_distance(x, y);
        let dome = 1.0 - smoothstep(0.0, self.feather_at(x, y), d);
        let dv = self.void_distance(x, y);
        let f = self.void_feather;
        let void = smoothstep(-f * 0.5, f * 0.5, dv);
        dome * void
    }
}

/// The driver's size and move of the scrim (the dome's nudge rows): `((width, height), (x, y))`.
fn plate_nudge(cfg: &AppConfig) -> ((f32, f32), (f32, f32)) {
    (
        (
            finite_clamp(cfg.oem_dash_width_scale, 1.0, 0.5, 1.6),
            finite_clamp(cfg.oem_dash_height_scale, 1.0, 0.5, 1.6),
        ),
        (
            cfg.oem_dash_offset_x.clamp(-600, 600) as f32,
            cfg.oem_dash_binnacle_offset_y.clamp(-600, 600) as f32,
        ),
    )
}

/// The opening a dash can be set into ([`crate::binnacle`]): the body of the car's plate as the
/// driver nudged it, inside the carbon's margin. 4K reference px. `None` for a car with no fit, or
/// with one of separate dials.
#[must_use]
pub fn opening(cfg: &AppConfig) -> Option<(f32, f32, f32, f32)> {
    let (scale, offset) = plate_nudge(cfg);
    cfg.oem_gauge_shapes.nudged(scale, offset).body()
}

/// Maps a 0..1 slider (0 = flat/square, 1 = round) to a superellipse exponent 4..2.
#[must_use]
pub fn exponent(slider: f32) -> f32 {
    4.0 - 2.0 * finite_clamp(slider, 0.7, 0.0, 1.0)
}

/// Hermite smoothstep.
#[must_use]
pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    if e1 <= e0 {
        return if x < e0 { 0.0 } else { 1.0 };
    }
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn finite_clamp(v: f32, d: f32, lo: f32, hi: f32) -> f32 {
    if v.is_finite() {
        v.clamp(lo, hi)
    } else {
        d
    }
}

/// Where a view's cluster goes, before the envelope clamp (which needs the envelope from the
/// tokens and happens in `fh6_kit::Layout::from_config`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewPlacement {
    /// The view.
    pub view: FitView,
    /// Anchor in 4K px.
    pub anchor: (f32, f32),
    /// Height offset in px at 4K (positive raises), ±240.
    pub height_offset_px: f32,
    /// Effective user scale (`ClusterScale` × the view's scale), 0.70–1.40.
    pub scale: f32,
    /// Safe zone in px at 4K.
    pub safe: SafeZone,
    /// Whether this view shows a cluster at all (chase HUD can be switched off).
    pub enabled: bool,
}

impl ViewPlacement {
    /// The placement for `view` from `cfg`.
    #[must_use]
    pub fn from_config(cfg: &AppConfig, view: FitView) -> Self {
        let (ax, ay, h, s, safe, enabled) = match view {
            FitView::Cockpit => (
                cfg.cockpit_anchor_x,
                cfg.cockpit_anchor_y,
                cfg.cockpit_height_offset_px,
                cfg.cockpit_cluster_scale,
                cfg.cockpit_safe_zone,
                true,
            ),
            FitView::Hood => (
                cfg.bonnet_anchor_x,
                cfg.bonnet_anchor_y,
                cfg.bonnet_height_offset_px,
                cfg.bonnet_cluster_scale,
                cfg.bonnet_safe_zone,
                true,
            ),
            FitView::Chase => (
                cfg.chase_anchor_x,
                cfg.chase_anchor_y,
                cfg.chase_height_offset_px,
                cfg.chase_cluster_scale,
                cfg.chase_safe_zone,
                cfg.chase_hud_enabled,
            ),
        };
        let global = finite_clamp(cfg.cluster_scale, 1.0, 0.05, 4.0);
        let view_scale = finite_clamp(s, 1.0, 0.05, 4.0);
        Self {
            view,
            anchor: (ax as f32, ay as f32),
            height_offset_px: finite_clamp(h, 0.0, -HEIGHT_OFFSET_MAX_PX, HEIGHT_OFFSET_MAX_PX),
            scale: (global * view_scale).clamp(USER_SCALE_MIN, USER_SCALE_MAX),
            safe,
            enabled,
        }
    }
}

/// Clamps an anchor so `envelope` (local units, scaled by `scale` px per unit, raised by
/// `height_offset` units) stays inside `screen` minus `safe` (all in target px). When the
/// envelope is larger than the safe area on an axis, it is centred on that axis.
///
/// `envelope` is `(min_x, min_y, max_x, max_y)`; `screen` is `(width, height)`; `safe` is the
/// zone already scaled to target px. Returns the clamped anchor in target px.
#[must_use]
pub fn clamp_anchor(
    anchor: (f32, f32),
    envelope: (f32, f32, f32, f32),
    scale: f32,
    height_offset: f32,
    screen: (f32, f32),
    safe: SafeZone,
) -> (f32, f32) {
    let (x0, y0, x1, y1) = envelope;
    let lift = height_offset * scale;
    let axis = |a: f32, lo_off: f32, hi_off: f32, lo: f32, hi: f32| -> f32 {
        // The envelope spans [a + lo_off, a + hi_off]; keep it in [lo, hi].
        let span = hi_off - lo_off;
        if span >= hi - lo {
            return (lo + hi) * 0.5 - (lo_off + hi_off) * 0.5;
        }
        a.clamp(lo - lo_off, hi - hi_off)
    };
    let x = axis(anchor.0, x0 * scale, x1 * scale, safe.side_px, screen.0 - safe.side_px);
    let y = axis(
        anchor.1,
        y0 * scale - lift,
        y1 * scale - lift,
        safe.top_px,
        screen.1 - safe.bottom_px,
    );
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stencil::MEASURED_CARS;

    #[test]
    fn the_speed_zoom_is_the_games_own_camera_layer() {
        // The layer as the game's file has it: enabled, unsprung, with this curve and strength.
        let xml = include_str!("../../../data/CameraPhysics.xml");
        let driver = xml
            .split("<DriverCam")
            .nth(1)
            .unwrap()
            .split("</DriverCam>")
            .next()
            .unwrap();
        let layer = driver
            .split("<Layer")
            .find(|l| {
                [
                    "Enabled=\"1\"",
                    "InputType=\"SpeedMPH\"",
                    "OutputType=\"FOV\"",
                    "Sprung=\"0\"",
                ]
                .iter()
                .all(|key| l.contains(key))
            })
            .expect("the speed layer");
        let value = |key: &str| -> f32 {
            let rest = layer
                .split(&format!(" {key}=\""))
                .nth(1)
                .unwrap_or_else(|| panic!("{key}"));
            rest.split('"').next().unwrap().parse().unwrap()
        };
        for (i, (mph, share)) in SPEED_FOV_CURVE.into_iter().enumerate() {
            assert_eq!(value(&format!("InputToParamCurveInput{i}")), mph);
            assert_eq!(value(&format!("InputToParamCurveOutput{i}")), share);
        }
        assert_eq!(value("Param.x"), SPEED_FOV_DEG);
        assert_eq!(value("InputClampMax"), SPEED_FOV_MAX_MPH);

        assert_eq!(speed_zoom(0.0, 80.0), 1.0);
        assert_eq!(speed_zoom(20.0, 80.0), 1.0);
        assert!(
            (speed_zoom(200.0, 80.0) - 0.9256).abs() < 5e-4,
            "{}",
            speed_zoom(200.0, 80.0)
        );
        let mut last = 1.0;
        for mph in 20..=300 {
            let k = speed_zoom(mph as f32, 80.0);
            assert!(k <= last && k > 0.89, "{mph} mph: {k}");
            last = k;
        }
        for bad in [f32::NAN, f32::INFINITY, -5.0] {
            assert_eq!(speed_zoom(bad, 80.0), 1.0);
        }
        assert!(speed_zoom(200.0, f32::NAN).is_finite());
    }

    #[test]
    fn no_dial_slides_out_from_under_the_plate_at_speed() {
        for (car, dials, _) in MEASURED_CARS {
            let cfg = AppConfig {
                oem_gauge_shapes: Stencil::from_shapes(dials),
                ..AppConfig::default()
            };
            let parked = ScrimFit::from_config(&cfg, FitView::Cockpit);
            assert_eq!(
                parked.at_speed(0.0, &cfg),
                parked,
                "parked, the plate is the learned one"
            );
            for mph in (0..=260).step_by(20) {
                let mph = mph as f32;
                let plate = parked.at_speed(mph, &cfg).stencil;
                let k = speed_zoom(mph, cfg.wheel_less_cockpit_fov);
                // Whether or not the game applies the layer, the dials stay under the plate with
                // most of the margin left.
                for zoom in [1.0, k] {
                    for dial in dials {
                        let at = dial.transformed(SCREEN_CENTRE, (zoom, zoom), (0.0, 0.0));
                        let (x0, y0, x1, y1) = at.bounds();
                        for i in 0..=40 {
                            for j in 0..=40 {
                                let x = x0 + (x1 - x0) * i as f32 / 40.0;
                                let y = y0 + (y1 - y0) * j as f32 / 40.0;
                                if at.distance(x, y) <= 0.0 {
                                    let d = plate.distance(x, y);
                                    assert!(d <= -20.0, "{car}, {mph} mph, zoom {zoom}: ({x}, {y}) has {} px", -d);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// The dome at full strength (the dome's own spec; the default is the carbon plate).
    fn cockpit() -> ScrimFit {
        let cfg = AppConfig {
            oem_dash_style: crate::config::ScrimStyle::Dome,
            oem_dash_opaque_pct: 100,
            ..AppConfig::default()
        };
        ScrimFit::from_config(&cfg, FitView::Cockpit)
    }

    #[test]
    fn the_default_is_the_frosted_plate_until_a_cluster_brings_its_own() {
        // TJX, 2026-12-15: "frosted darkest".
        let s = ScrimFit::from_config(&AppConfig::default(), FitView::Cockpit);
        assert_eq!(s.style, ScrimStyle::CarbonFrosted);
        assert_eq!(s.opacity, 1.0);
        // The kit draws one of the real covers, whatever the config says.
        for style in ScrimStyle::ALL {
            let cfg = AppConfig {
                oem_dash_style: style,
                ..AppConfig::default()
            };
            let drawn = ScrimFit::from_config(&cfg, FitView::Cockpit).style;
            assert_ne!(drawn, ScrimStyle::ClusterOwn);
            assert!(
                drawn == style || style == ScrimStyle::ClusterOwn,
                "{style} draws {drawn}"
            );
        }
    }

    #[test]
    fn every_plate_makes_room_for_a_dash_and_the_dome_does_not() {
        let body = crate::stencil::GaugeShape::round_rect(1300.0, 1540.0, 2530.0, 1950.0, 4.0);
        let around = (1188.0, 1439.0, 2652.0, 2080.0);
        for style in ScrimStyle::ALL {
            for shapes in [Stencil::EMPTY, Stencil::from_shapes(&[body])] {
                let cfg = AppConfig {
                    oem_dash_style: style,
                    oem_gauge_shapes: shapes,
                    ..AppConfig::default()
                };
                let fit = ScrimFit::from_config(&cfg, FitView::Cockpit);
                let held = fit.holding(around);
                if !style.is_plate() {
                    assert_eq!(held, fit, "{style}");
                    continue;
                }
                let (x0, y0, x1, y1) = held.stencil.body().expect("a plate");
                assert!(
                    x0 <= around.0 && y0 <= around.1 && x1 >= around.2 && y1 >= around.3,
                    "{style}: ({x0}, {y0}) to ({x1}, {y1})"
                );
            }
        }
    }

    #[test]
    fn a_car_with_no_fit_gets_the_large_plate_until_it_is_learned() {
        let s = ScrimFit::from_config(&AppConfig::default(), FitView::Cockpit);
        assert_eq!(s.stencil, Stencil::unfitted_board().grown(DEFAULT_MARGIN));
        assert!((s.pool - 0.82).abs() < 1e-6);
        let hood = ScrimFit::from_config(&AppConfig::default(), FitView::Hood);
        assert_eq!(hood.pool, 0.0);

        let cfg = AppConfig {
            oem_gauge_shapes: Stencil::from_shapes(&[crate::stencil::GaugeShape::Circle {
                cx: 1800.0,
                cy: 1490.0,
                r: 80.0,
            }]),
            oem_gauge_margin_px: 10.0,
            oem_dash_offset_x: 6,
            ..AppConfig::default()
        };
        let s = ScrimFit::from_config(&cfg, FitView::Cockpit);
        assert_eq!(
            s.stencil.shapes(),
            &[crate::stencil::GaugeShape::Circle {
                cx: 1806.0,
                cy: 1490.0,
                r: 90.0
            }]
        );
    }

    #[test]
    fn the_plate_stays_on_the_binnacle_when_the_cluster_moves() {
        let mut cfg = AppConfig::default();
        let before = ScrimFit::from_config(&cfg, FitView::Cockpit);
        cfg.cockpit_height_offset_px = 120.0;
        let after = ScrimFit::from_config(&cfg, FitView::Cockpit);
        assert_eq!(before.stencil, after.stencil, "fixed on the screen");
        let p = (1920.0, 1500.0);
        let (a, b) = (before.to_local(p), after.to_local(p));
        assert!(
            (b.1 - a.1 - 120.0).abs() < 1e-3,
            "in the cluster's space it moves down by the raise"
        );
    }

    #[test]
    fn default_dome_matches_scrim_fit_spec() {
        let s = cockpit();
        assert_eq!(s.opacity, 1.0);
        assert_eq!(s.center, (0.0, -75.0), "75 px above the anchor (1920, 1760 at 4K)");
        assert_eq!(s.semi_axes, (640.0, 470.0), "default width works as shipped");
        assert!((s.exponent_top - 2.6).abs() < 1e-5);
        assert!((s.exponent_bottom - 2.6).abs() < 1e-5);
        assert_eq!(s.feather.0, 96.0);
        assert_eq!(s.feather.1, 120.0);
        assert!((s.feather.2 - 140.0).abs() < 1e-3);
    }

    #[test]
    fn dome_and_void_stay_on_the_binnacle_when_the_cluster_moves() {
        let cfg = AppConfig {
            cockpit_height_offset_px: 170.0,
            ..AppConfig::default()
        };
        let s = ScrimFit::from_config(&cfg, FitView::Cockpit);
        // The cluster origin is raised by 170; the dome centre moves down by 170 in local units,
        // i.e. it stays at 75 px above the anchor on screen.
        assert_eq!(s.center, (0.0, -75.0 + 170.0));
        assert_eq!(s.void_top, COLUMN_VOID_TOP_DY + 170.0);
        let wild = AppConfig {
            cockpit_height_offset_px: 9999.0,
            ..AppConfig::default()
        };
        assert_eq!(ScrimFit::from_config(&wild, FitView::Cockpit).center.1, -75.0 + 240.0);
    }

    #[test]
    fn a_shifted_scrim_covers_the_same_shape_further_along() {
        let (at, moved) = (cockpit(), cockpit().shifted(-30.0, 240.0));
        for y in (-700..900).step_by(20) {
            for x in (-900..900).step_by(20) {
                let (x, y) = (x as f32, y as f32);
                assert_eq!(moved.coverage(x - 30.0, y + 240.0), at.coverage(x, y), "at ({x}, {y})");
            }
        }
        assert_eq!(moved.opacity, at.opacity);
        assert_eq!(at.shifted(0.0, 0.0), at);
        // The plate, whose outline is in screen px, moves by as much at every scale.
        for scale in [0.85, 1.0, 1.4] {
            let at = ScrimFit {
                cluster_scale: scale,
                ..at
            };
            let (own, moved) = (
                at.to_local((1500.0, 1700.0)),
                at.shifted(-30.0, 240.0).to_local((1500.0, 1700.0)),
            );
            assert!((moved.0 - own.0 + 30.0).abs() < 1e-3, "{own:?} {moved:?}");
            assert!((moved.1 - own.1 - 240.0).abs() < 1e-3, "{own:?} {moved:?}");
        }
    }

    #[test]
    fn dome_shape_test_at_the_envelope() {
        // SCRIM_FIT §2: core half-width 592 at y 1515, 640 at 1760, 541 at 2075 (4K, anchor 1835).
        let s = cockpit();
        for (y4k, half) in [(1515.0, 592.0), (1760.0, 640.0), (2075.0, 541.0)] {
            let y = y4k - 1835.0;
            let d_in = s.dome_distance(half - 6.0, y);
            let d_out = s.dome_distance(half + 6.0, y);
            assert!(
                d_in < 0.0 && d_out > 0.0,
                "edge near x={half} at y={y4k}: {d_in} {d_out}"
            );
        }
    }

    #[test]
    fn core_is_opaque_and_feather_falls_to_zero() {
        let s = cockpit();
        assert_eq!(s.coverage(0.0, -75.0), 1.0, "centre is OLED core");
        assert_eq!(s.coverage(0.0, 150.0), 1.0, "behind the cluster");
        // Top edge at local y = -75 - 470 = -545; feather 96 above it.
        assert_eq!(s.coverage(0.0, -545.0 + 5.0), 1.0);
        let mid = s.coverage(0.0, -545.0 - 48.0);
        assert!(mid > 0.3 && mid < 0.7, "half way through the feather: {mid}");
        assert_eq!(s.coverage(0.0, -545.0 - 100.0), 0.0);
        assert_eq!(s.coverage(-1000.0, 0.0), 0.0, "A-pillar vent stays clear");
    }

    #[test]
    fn coverage_is_monotonic_outwards() {
        let s = cockpit();
        let mut prev = 1.0;
        for i in 0..200 {
            let y = -400.0 - i as f32 * 2.0;
            let c = s.coverage(0.0, y);
            assert!(c <= prev + 1e-6, "no banding steps back up at y={y}");
            prev = c;
        }
    }

    #[test]
    fn core_covers_about_80_percent_of_the_envelope() {
        let s = cockpit();
        let (mut inside, mut n) = (0, 0);
        for iy in 0..56 {
            for ix in 0..144 {
                let (x, y) = (-720.0 + ix as f32 * 10.0 + 5.0, -320.0 + iy as f32 * 10.0 + 5.0);
                n += 1;
                if s.dome_distance(x, y) <= 0.0 && s.void_distance(x, y) > 0.0 {
                    inside += 1;
                }
            }
        }
        let share = inside as f32 / n as f32;
        assert!(share > 0.78 && share < 0.92, "core covers {share:.3} of the envelope");
    }

    #[test]
    fn column_void_opens_below_the_cluster_only() {
        let s = cockpit();
        assert_eq!(s.coverage(0.0, 240.0), 1.0, "cluster bottom still on black");
        assert!(s.coverage(0.0, 330.0) < 0.05, "column void below the envelope");
        assert_eq!(s.coverage(200.0, 330.0), 1.0, "void is narrow");
        let none = ScrimFit {
            void_half_width: 0.0,
            ..s
        };
        assert_eq!(none.coverage(0.0, 330.0), 1.0);
    }

    #[test]
    fn hood_and_chase_force_zero() {
        let cfg = AppConfig::default();
        assert!(!ScrimFit::from_config(&cfg, FitView::Hood).visible());
        assert!(!ScrimFit::from_config(&cfg, FitView::Chase).visible());
        let half = AppConfig {
            oem_dash_opaque_pct: 50,
            ..AppConfig::default()
        };
        assert_eq!(ScrimFit::from_config(&half, FitView::Cockpit).opacity, 0.5);
    }

    #[test]
    fn parameters_move_and_shape_the_dome() {
        let cfg = AppConfig {
            oem_dash_offset_x: 40,
            oem_dash_binnacle_offset_y: -30,
            oem_dash_width_scale: 1.2,
            oem_dash_height_scale: 0.8,
            oem_dash_top_arch: 0.0,
            oem_dash_corner_softness: 1.0,
            oem_dash_feather_px: 64.0,
            ..AppConfig::default()
        };
        let s = ScrimFit::from_config(&cfg, FitView::Cockpit);
        assert_eq!(s.center, (40.0, -105.0));
        assert_eq!(s.semi_axes, (768.0, 376.0));
        assert_eq!((s.exponent_top, s.exponent_bottom), (4.0, 2.0));
        assert_eq!(s.feather.0, 64.0);
    }

    #[test]
    fn placement_per_view_and_scale_clamp() {
        let cfg = AppConfig {
            cluster_scale: 1.2,
            cockpit_cluster_scale: 1.5,
            bonnet_height_offset_px: 999.0,
            chase_hud_enabled: false,
            ..AppConfig::default()
        };
        let c = ViewPlacement::from_config(&cfg, FitView::Cockpit);
        assert_eq!(c.anchor, (1920.0, 1835.0));
        assert_eq!(c.scale, USER_SCALE_MAX);
        let h = ViewPlacement::from_config(&cfg, FitView::Hood);
        assert_eq!(h.anchor, (1920.0, 1760.0));
        assert_eq!(h.height_offset_px, 240.0);
        let ch = ViewPlacement::from_config(&cfg, FitView::Chase);
        assert_eq!(ch.anchor, (1920.0, 1900.0));
        assert!(!ch.enabled);
        assert!((ch.scale - 0.96).abs() < 1e-5);
    }

    #[test]
    fn clamp_keeps_envelope_on_screen() {
        let env = (-720.0, -320.0, 720.0, 240.0);
        let safe = SafeZone::default();
        // Default cockpit: already inside.
        assert_eq!(
            clamp_anchor((1920.0, 1835.0), env, 1.0, 0.0, (3840.0, 2160.0), safe),
            (1920.0, 1835.0)
        );
        // Lowered by 240 at scale 1.4: bottom 1835 + 240*1.4 + 240*1.4 would leave the screen.
        let (_, y) = clamp_anchor((1920.0, 1835.0), env, 1.4, -240.0, (3840.0, 2160.0), safe);
        assert!(y + 240.0 * 1.4 + 240.0 * 1.4 <= 2120.0 + 1e-3);
        // Anchor dragged off the left edge.
        let (x, _) = clamp_anchor((100.0, 1835.0), env, 1.0, 0.0, (3840.0, 2160.0), safe);
        assert_eq!(x, 160.0 + 720.0);
        // Wider than the screen: centred.
        let (x, _) = clamp_anchor((0.0, 1000.0), env, 4.0, 0.0, (3840.0, 2160.0), safe);
        assert_eq!(x, 1920.0);
    }
}
