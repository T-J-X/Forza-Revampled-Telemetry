//! The zone table of `AmgMbuxSuperscreen` as data (local 4K px round the cockpit anchor, y down).
//!
//! It follows Penpot board v6 (page "07 · AmgMbuxSuperscreen", boards "v6 · <state>"): the W214
//! Sporty display's crescents (lunes), side scales and widgets round TJS's sky tunnel (a dusk sky
//! seen through a tube whose walls light from the far end towards the driver as the rev counter,
//! and a road that starts to glow near the limiter). There is no housing: every part floats on OLED black inside the cockpit
//! envelope (−720, −320, 1440 × 560) over a soft charcoal stage with no edge. Keep the plate geometry in step with
//! `tools/asset-forge/src/recipes/amg_mbux_superscreen.rs`.
use fh6_kit::{deg, vec2, Color, Gradient, Rect, Vec2};

/// Crescent outline samples per edge (the outer arc and the tapered inner edge).
pub(super) const CRESCENT_SAMPLES: usize = 33;
/// The tunnel's rings (the rev counter): the ribs on the Blender plate, lit by the cluster.
pub(super) const RINGS: usize = 12;
/// The nearest rings: hot below the shift point, pale from it on, the alarm red on the limiter.
pub(super) const RED_RINGS: usize = 3;
/// The rings' perspective ease: the near ones spread further apart.
pub(super) const RING_EASE: f32 = 1.7;
/// Points of the sky window's outline (the tunnel's circle above the horizon).
pub(super) const SKY_SAMPLES: usize = 48;
/// Ticks on a side scale (major every `SCALE_MAJOR_EVERY`).
pub(super) const SCALE_TICKS: usize = 21;
/// See [`SCALE_TICKS`].
pub(super) const SCALE_MAJOR_EVERY: usize = 5;

/// How far round from 9 and 3 o'clock the limiter's red dots reach in the gap (degrees): their light
/// is gone just inside the crescents' tips.
const GAP_HALF_DEG: f32 = 58.0;
/// Slabs of the gap's ground on each side, from its upper end to its lower end.
pub(super) const GAP_SLABS: usize = 24;

/// Geometry of the cockpit view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Geom {
    /// The soft charcoal stage behind everything: centre and radii (an ellipse with no edge).
    pub stage: Vec2,
    /// See [`Geom::stage`].
    pub stage_r: Vec2,
    /// Centre of the tunnel rev counter (the crescents' circle).
    pub tunnel: Vec2,
    /// Outer radius of the two red crescents.
    pub crescent_r: f32,
    /// Crescent thickness at its middle (9 and 3 o'clock): a lune, its inner edge one circular
    /// arc that meets the outer circle at pointed tips.
    pub crescent_w: f32,
    /// Half the crescent's span round 9 (and 3) o'clock (radians).
    pub crescent_half: f32,
    /// The far ring (by the horizon): centre and radius.
    pub ring_far: Vec2,
    /// See [`Geom::ring_far`].
    pub ring_far_r: f32,
    /// The gap the near ring leaves inside the crescents.
    pub ring_inset: f32,
    /// The horizon (y): the sky ends and the road starts here.
    pub horizon: f32,
    /// The rings fade over this height above the horizon, to this share of their light at the
    /// top (the sky shows through them).
    pub ceiling_fade: f32,
    /// See [`Geom::ceiling_fade`].
    pub ceiling_floor: f32,
    /// The rect one turn of the sky plate covers (it wraps left to right; its bottom edge is the
    /// horizon).
    pub sky: Rect,
    /// The road: a trapezoid with these y values and half widths.
    pub floor_top_half: f32,
    /// See [`Geom::floor_top_half`].
    pub floor_bottom: f32,
    /// See [`Geom::floor_top_half`].
    pub floor_bottom_half: f32,
    /// Speed (cap middle) and its cap height.
    pub speed: Vec2,
    /// See [`Geom::speed`].
    pub speed_cap: f32,
    /// The speed's unit, left-aligned to the right of three digits (cap middle of its start).
    pub speed_unit: Vec2,
    /// The speed unit's cap height (larger than the other units: it sits over the sky).
    pub speed_unit_cap: f32,
    /// The rpm readout on the road (cap middle) and its cap height; its unit below.
    pub rpm: Vec2,
    /// See [`Geom::rpm`].
    pub rpm_cap: f32,
    /// See [`Geom::rpm`].
    pub rpm_unit: Vec2,
    /// The side scales (torque left, power right) round the tunnel centre: the band's inner and
    /// outer radius, and the left band's lower and upper angle; the right band mirrors them.
    pub band_in: f32,
    /// See [`Geom::band_in`].
    pub band_out: f32,
    /// See [`Geom::band_in`].
    pub scale_from: f32,
    /// See [`Geom::band_in`].
    pub scale_to: f32,
    /// The share of the band the scale uses (its zero and its top), inside the band's ends.
    pub scale_span: Vec2,
    /// Radius of the scale numerals' centres (on the band, inside the ticks), and their cap.
    pub scale_numeral_r: f32,
    /// See [`Geom::scale_numeral_r`].
    pub scale_cap: f32,
    /// Live torque (left) and power (right) values (cap middle), their cap, and their units.
    pub torque_value: Vec2,
    /// See [`Geom::torque_value`].
    pub power_value: Vec2,
    /// See [`Geom::torque_value`].
    pub value_cap: f32,
    /// See [`Geom::torque_value`].
    pub value_unit_dy: f32,
    /// G-force widget (left) and engine-data widget (right): centre and radius.
    pub g_widget: Vec2,
    /// See [`Geom::g_widget`].
    pub boost_widget: Vec2,
    /// See [`Geom::g_widget`].
    pub widget_r: f32,
    /// How far a widget's title sits above its ring (to the cap middle).
    pub title_dy: f32,
    /// The engaged gear (cap middle) and its cap; the `M` before it
    /// (its right edge sits this far left of the gear's left edge) and its cap.
    pub gear: Vec2,
    /// See [`Geom::gear`].
    pub gear_cap: f32,
    /// See [`Geom::gear`].
    pub m_gap: f32,
    /// See [`Geom::gear`].
    pub m_cap: f32,
    /// The car's logo painted on the road: its near and far edge (local y) and its half width
    /// as a share of the road's half width there.
    pub logo_near: f32,
    /// See [`Geom::logo_near`].
    pub logo_far: f32,
    /// See [`Geom::logo_near`].
    pub logo_lat: f32,
    /// Cap height of titles, and of units and small labels.
    pub label_cap: f32,
    /// See [`Geom::label_cap`].
    pub unit_cap: f32,
    /// The plates' rects (each covers its rect 1:1): the tunnel hardware, the tunnel walls, the
    /// left crescent and its glow, the road's glow and the G-Force dish.
    pub assembly_rect: Rect,
    /// See [`Geom::assembly_rect`].
    pub walls_rect: Rect,
    /// See [`Geom::assembly_rect`].
    pub crescent_rect: Rect,
    /// See [`Geom::assembly_rect`].
    pub crescent_glow_rect: Rect,
    /// See [`Geom::assembly_rect`].
    pub road_rect: Rect,
    /// See [`Geom::assembly_rect`].
    pub dish_rect: Rect,
    /// The margin the lens plate keeps round its widget.
    pub lens_margin: f32,
    /// The limiter's cell, one a side in the gap at 9 and 3 o'clock: the size of its dark bed, which
    /// ends before the red line on the crescent's edge.
    pub cell_bed: Vec2,
}

impl Geom {
    /// The cockpit table. The dash draws only in the cockpit view (catalog row 4).
    pub(super) const COCKPIT: Geom = Geom {
        stage: Vec2 { x: 0.0, y: -36.0 },
        stage_r: Vec2 { x: 760.0, y: 300.0 },
        tunnel: Vec2 { x: 0.0, y: -36.0 },
        crescent_r: 300.0,
        crescent_w: 76.0,
        crescent_half: std::f32::consts::FRAC_PI_3, // 60°
        ring_far: Vec2 { x: 0.0, y: -60.0 },
        ring_far_r: 64.0,
        ring_inset: 22.0,
        horizon: -58.0,
        ceiling_fade: 90.0,
        ceiling_floor: 0.08,
        sky: Rect {
            min: Vec2 { x: -512.0, y: -282.0 },
            max: Vec2 { x: 512.0, y: -58.0 },
        },
        floor_top_half: 44.0,
        floor_bottom: 200.0,
        floor_bottom_half: 214.0,
        speed: Vec2 { x: 0.0, y: -186.0 },
        speed_cap: 58.0,
        speed_unit: Vec2 { x: 0.0, y: -134.0 },
        speed_unit_cap: 15.0,
        rpm: Vec2 { x: 0.0, y: 36.0 },
        rpm_cap: 46.0,
        rpm_unit: Vec2 { x: 0.0, y: 72.0 },
        band_in: 312.0,
        band_out: 392.0,
        scale_from: 2.617_994, // 150°
        scale_to: 3.769_911,   // 216°
        scale_span: Vec2 { x: 0.08, y: 0.92 },
        scale_numeral_r: 338.0,
        scale_cap: 22.0,
        torque_value: Vec2 { x: -400.0, y: 163.0 },
        power_value: Vec2 { x: 400.0, y: 163.0 },
        value_cap: 28.0,
        value_unit_dy: 33.0,
        g_widget: Vec2 { x: -500.0, y: -52.0 },
        boost_widget: Vec2 { x: 500.0, y: -52.0 },
        widget_r: 76.0,
        title_dy: 32.0,
        gear: Vec2 { x: 604.0, y: 121.0 },
        gear_cap: 112.0,
        m_gap: 6.0,
        m_cap: 25.0,
        logo_near: 126.0,
        logo_far: 92.0,
        logo_lat: 0.40,
        label_cap: 20.0,
        unit_cap: 18.0,
        assembly_rect: Rect {
            min: Vec2 { x: -404.0, y: -280.0 },
            max: Vec2 { x: 404.0, y: 208.0 },
        },
        walls_rect: Rect {
            min: Vec2 { x: -206.0, y: -242.0 },
            max: Vec2 { x: 206.0, y: 170.0 },
        },
        crescent_rect: Rect {
            min: Vec2 { x: -304.0, y: -300.0 },
            max: Vec2 { x: -144.0, y: 228.0 },
        },
        crescent_glow_rect: Rect {
            min: Vec2 { x: -334.0, y: -330.0 },
            max: Vec2 { x: -114.0, y: 258.0 },
        },
        road_rect: Rect {
            min: Vec2 { x: -216.0, y: -60.0 },
            max: Vec2 { x: 216.0, y: 202.0 },
        },
        dish_rect: Rect {
            min: Vec2 { x: -578.0, y: -130.0 },
            max: Vec2 { x: -422.0, y: 26.0 },
        },
        lens_margin: 12.0,
        cell_bed: Vec2 { x: 18.0, y: 42.0 },
    };

    /// Angle (screen convention) of the left crescent at fill `t` (0 = bottom tip, 1 = top tip).
    pub(super) fn crescent_angle(&self, t: f32) -> f32 {
        deg(180.0) - self.crescent_half + 2.0 * self.crescent_half * t
    }

    /// The lune's inner circle: how far its centre sits across the axis from the tunnel centre,
    /// and its radius (it meets the outer circle at the tips and leaves `crescent_w` at 9 and 3
    /// o'clock).
    pub(super) fn lune(&self) -> (f32, f32) {
        let (r, w) = (self.crescent_r, self.crescent_w);
        let d = (r * r - (r - w) * (r - w)) / (2.0 * (r - w - r * self.crescent_half.cos()));
        (d, r - w + d)
    }

    /// The gap's outer edge, a circle 4 px before a crescent's: how far its centre sits across the axis
    /// from the tunnel's middle, and its radius.
    fn gap_edge(&self) -> (f32, f32) {
        let (d, r) = self.lune();
        (d, r - 4.0)
    }

    /// How far above and below the tunnel's middle the gap closes: where its outer edge meets the ray
    /// it ends on, [`GAP_HALF_DEG`] from 9 or 3 o'clock.
    pub(super) fn gap_top(&self) -> f32 {
        let (sin, cos) = GAP_HALF_DEG.to_radians().sin_cos();
        let (d, r) = self.gap_edge();
        ((r * r - (d * sin).powi(2)).max(0.0).sqrt() - d * cos) * sin
    }

    /// The gap between the tunnel and a crescent, `dy` from the tunnel's middle: the distances from
    /// its axis where it starts (2.5 px outside the tube) and ends (4 px before the crescent). It
    /// starts past its end where there is no gap.
    pub(super) fn gap(&self, dy: f32) -> (f32, f32) {
        let tube = self.crescent_r - self.crescent_w - self.ring_inset + 2.5;
        let (d, r) = self.gap_edge();
        let near = (tube * tube - dy * dy).max(0.0).sqrt();
        let far = (r * r - dy * dy).max(0.0).sqrt() - d;
        (near.max(dy.abs() / GAP_HALF_DEG.to_radians().tan()), far)
    }

    /// Slab `i` of [`GAP_SLABS`] of the gap's ground on the right, from the tunnel's middle. Each
    /// overlaps the next by `lap` both ways, so no seam shows.
    pub(super) fn gap_slab(&self, i: usize, lap: f32) -> [Vec2; 4] {
        let top = self.gap_top();
        let edge = |i: usize| {
            let dy = top * (2.0 * i as f32 / GAP_SLABS as f32 - 1.0);
            let (near, far) = self.gap(dy);
            (dy, near, far.max(near))
        };
        let ((y0, n0, f0), (y1, n1, f1)) = (edge(i), edge(i + 1));
        [
            vec2(n0, y0 - lap),
            vec2(f0, y0 - lap),
            vec2(f1, y1 + lap),
            vec2(n1, y1 + lap),
        ]
    }

    /// The light of the gap at `q` from the tunnel's middle, by the angle round it: 1 at 9 and 3
    /// o'clock, 0 at the gap's ends.
    pub(super) fn gap_level(q: Vec2) -> f32 {
        let a = q.y.abs().atan2(q.x.abs()).to_degrees() / GAP_HALF_DEG;
        (a.min(1.0) * core::f32::consts::FRAC_PI_2).cos().powi(2)
    }

    /// The gap's ground on `side`: `color` in the light of [`Geom::gap_level`].
    pub(super) fn gap_ground(&self, side: f32, color: Color) -> Gradient {
        // t = 0 is a quarter turn before 9 or 3 o'clock.
        let start = -side.signum() * core::f32::consts::FRAC_PI_2;
        let mut paint = Gradient::conic(self.tunnel, start);
        for u in [-1.0_f32, -0.82, -0.55, -0.2, 0.2, 0.55, 0.82, 1.0] {
            let a = deg(u * GAP_HALF_DEG);
            let level = Self::gap_level(vec2(a.cos(), a.sin()));
            paint = paint.stop(0.25 + a / core::f32::consts::TAU, color.fade(level));
        }
        paint
    }

    /// The middle of the limiter's cell on `side`: in the gap at 9 or 3 o'clock.
    pub(super) fn cell(&self, side: f32) -> Vec2 {
        let (near, far) = self.gap(0.0);
        self.tunnel + vec2(side * 0.5 * (near + far), 0.0)
    }

    /// Thickness of the crescent along its ray at fill `t`: 0 at the tips, `crescent_w` in the
    /// middle.
    pub(super) fn crescent_width(&self, t: f32) -> f32 {
        let (d, r_in) = self.lune();
        // The ray at angle `a` off the axis toward the crescent meets the inner circle (its
        // centre at distance d across the axis) where |p + d| = r_in.
        let a = (self.crescent_angle(t) - core::f32::consts::PI).abs();
        let along = -d * a.cos();
        let reach = along + (along * along - (d * d - r_in * r_in)).max(0.0).sqrt();
        (self.crescent_r - reach).clamp(0.0, self.crescent_w)
    }

    /// The point on the left crescent's outer edge (`inset` 0) or inner edge (`inset` 1) at
    /// fill `t`; `side` −1 is the left crescent and +1 its mirror on the right.
    pub(super) fn crescent_point(&self, t: f32, inset: f32, side: f32) -> Vec2 {
        let a = self.crescent_angle(t);
        let r = self.crescent_r - self.crescent_width(t) * inset;
        let p = vec2(a.cos(), a.sin()) * r;
        vec2(if side < 0.0 { p.x } else { -p.x }, p.y) + self.tunnel
    }

    /// The angle of a side scale at `t` (0 = the band's lower end, 1 = its upper end) on `side`.
    pub(super) fn band_angle(&self, t: f32, side: f32) -> f32 {
        let a = self.scale_from + (self.scale_to - self.scale_from) * t.clamp(0.0, 1.0);
        if side < 0.0 {
            a
        } else {
            deg(180.0) - a
        }
    }

    /// The band position of a scale value `v` (0 = zero, 1 = full).
    pub(super) fn scale_t(&self, v: f32) -> f32 {
        self.scale_span.x + (self.scale_span.y - self.scale_span.x) * v.clamp(0.0, 1.0)
    }

    /// A point on a side scale at value `v` (0 = zero, 1 = full), radius `r`.
    pub(super) fn scale_point(&self, v: f32, r: f32, side: f32) -> Vec2 {
        let a = self.band_angle(self.scale_t(v), side);
        self.tunnel + vec2(a.cos(), a.sin()) * r
    }

    /// Centre and radius of ring `k` (0 = the far one, by the horizon; [`RINGS`] − 1 the near
    /// one, just inside the crescents): the centre slides from the far ring's to the tunnel
    /// centre and the radius grows with the perspective ease, as in the recipe's `ring_table`.
    pub(super) fn ring(&self, k: usize) -> (Vec2, f32) {
        let e = ((k as f32 + 1.0) / RINGS as f32).powf(RING_EASE);
        let r1 = self.crescent_r - self.crescent_w - self.ring_inset;
        (
            self.ring_far + (self.tunnel - self.ring_far) * e,
            self.ring_far_r + (r1 - self.ring_far_r) * e,
        )
    }

    /// The point the sky and the horizon lean about with lateral G.
    pub(super) fn horizon_pivot(&self) -> Vec2 {
        vec2(self.tunnel.x, self.horizon)
    }

    /// The sky window: the near ring's circle above the horizon, in the frame leaned by `tilt`
    /// about [`Geom::horizon_pivot`] (the circle stays put on screen; the horizon leans), into
    /// `out`. Returns the number of points (0 when the horizon misses the circle).
    pub(super) fn sky_window(&self, tilt: f32, out: &mut [Vec2; SKY_SAMPLES]) -> usize {
        let (c, r) = self.ring(RINGS - 1);
        let pivot = self.horizon_pivot();
        let c = pivot + (c - pivot).rotate(-tilt);
        let dy = self.horizon - c.y;
        if dy.abs() >= r {
            return 0;
        }
        let hx = (r * r - dy * dy).sqrt();
        let a0 = dy.atan2(-hx);
        let mut a1 = dy.atan2(hx);
        // Run over the top (screen up is −90°).
        if a1 < a0 {
            a1 += core::f32::consts::TAU;
        }
        let n = SKY_SAMPLES;
        for (i, p) in out.iter_mut().enumerate() {
            let a = a0 + (a1 - a0) * i as f32 / (n - 1) as f32;
            *p = c + vec2(a.cos(), a.sin()) * r;
        }
        n
    }

    /// The four corners of the road (clockwise from top left).
    pub(super) fn floor(&self) -> [Vec2; 4] {
        [
            vec2(-self.floor_top_half, self.horizon),
            vec2(self.floor_top_half, self.horizon),
            vec2(self.floor_bottom_half, self.floor_bottom),
            vec2(-self.floor_bottom_half, self.floor_bottom),
        ]
    }

    /// The rect a widget's plate covers.
    pub(super) fn widget_rect(&self, center: Vec2, margin: f32) -> Rect {
        Rect::from_center_size(center, Vec2::splat((self.widget_r + margin) * 2.0))
    }
}
