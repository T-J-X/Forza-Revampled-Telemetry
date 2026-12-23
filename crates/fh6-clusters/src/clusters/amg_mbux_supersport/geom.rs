//! The Supersport tunnel's geometry and maths, measured 1:1 on the frontal SL 55 (R232) photo at
//! scale 0.92 (`RESEARCH.md`, board v4). Local 4K px round the cockpit anchor, y down; angles in
//! degrees, 0 = horizontal outwards from the vanishing point, positive = below it.
//!
//! Zone table (cockpit, local px):
//!
//! | Zone | Where | Size |
//! |---|---|---|
//! | vanishing point | (0, −20) | |
//! | mesh (tunnel end) | circle r 195 round the vanishing point | |
//! | rev scales | rays at 4.3° below, from r 195 to r 560, mirrored | 365 px each |
//! | walls (fire) | arcs centred on the vanishing point, −26° .. +17.4°, at the rpm's radius | |
//! | frame | circle r 590, clipped at y −300 | |
//! | mouths (shift, limiter) | arcs r 174.5 to 185.5, −50° .. +17.4°, and r 585.5 to 590.5, −27° .. +17.4° | up to 11 and 5 wide |
//! | limiter cell | from the limiter's radius 24.5 px outwards, 4.0° .. 7.2° below, mirrored | 27 x 34 |
//! | floor | between the 17.4° rays, mesh → y 145 (sag 8) | 1054 px at the front |
//! | torque / power arcs | r 640, −24° .. +4°, left / right | |
//! | speed | centre (0, −246), cap 74 | 3 cells |
//! | gear | centre 20 px above the vanishing point (clear of the floor), cap 150 | 2 cells (gear 10) |
//! | hills | (−596, −152, 372, 170) and mirrored | |
//! | logo | (−120, 174, 240, 56) | |
//!
//! The asset recipe `tools/asset-forge/src/recipes/amg_mbux_supersport.rs` builds the tunnel
//! plate and the hills from the same numbers.
use fh6_kit::{vec2, Rect, Vec2};

/// One view's geometry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geom {
    /// Vanishing point.
    pub vp: Vec2,
    /// Mesh (far end) radius: the rev scales start here.
    pub r_mesh: f32,
    /// Radius of the scale's end.
    pub r_end: f32,
    /// Frame radius.
    pub r_frame: f32,
    /// Torque and power arc radius.
    pub r_arc: f32,
    /// The tunnel's far mouth, the ring round the gear: its light ends half of `mouth_w` outside this
    /// radius and grows inwards from there.
    pub r_ring: f32,
    /// The tunnel's near mouth, the frame's rim: the middle of its light.
    pub r_rim: f32,
    /// How wide the rim's light is.
    pub mouth_w: f32,
    /// The top end of the ring's light above the horizontal (degrees).
    pub ring_top_deg: f32,
    /// The rim's top end (degrees above the horizontal): under the top clip's fade.
    pub rim_top_deg: f32,
    /// The limiter's flashing cell: its two ends below the horizontal (degrees). It covers the
    /// scale line and stands clear of the scale's last figure.
    pub cell_deg: (f32, f32),
    /// The cell's width, from the limiter's radius outwards. It ends short of the rim's light for
    /// every limiter, so no pixel of the rim changes with it.
    pub cell_w: f32,
    /// The rev scale ray below the horizontal (degrees).
    pub scale_deg: f32,
    /// The floor ray below the horizontal (degrees).
    pub floor_deg: f32,
    /// The walls' top tip above the horizontal (degrees).
    pub wall_top_deg: f32,
    /// Top clip of the tunnel (local y).
    pub clip_top: f32,
    /// The floor's front edge (local y) and the sag of its curve.
    pub floor_front: f32,
    /// Sag of the floor's front edge at the centre.
    pub floor_sag: f32,
    /// Torque and power arcs: top tip and zero (degrees, − above).
    pub arc_top_deg: f32,
    /// The arcs' zero end (degrees, below).
    pub arc_zero_deg: f32,
    /// Speed numeral centre and cap height.
    pub speed: Vec2,
    /// Speed cap height.
    pub speed_cap: f32,
    /// Gear cap height.
    pub gear_cap: f32,
    /// Spacing of the gear strip's side numerals from the centre.
    pub gear_strip: f32,
    /// Cap height of the torque and power live values.
    pub value_cap: f32,
    /// The live values ride the fill at this offset outside the arc.
    pub value_off: f32,
    /// The left hills sprite (the right one is its mirror).
    pub hills: Rect,
    /// The logo zone.
    pub logo: Rect,
    /// The envelope the Blender plate covers.
    pub plate: Rect,
}

/// The cockpit view.
pub const COCKPIT: Geom = Geom {
    vp: vec2(0.0, -20.0),
    r_mesh: 195.0,
    r_end: 560.0,
    r_frame: 590.0,
    r_arc: 640.0,
    r_ring: 183.0,
    r_rim: 588.0,
    mouth_w: 5.0,
    ring_top_deg: 50.0,
    rim_top_deg: 27.0,
    cell_deg: (4.0, 7.2),
    cell_w: 24.5,
    scale_deg: 4.3,
    floor_deg: 17.4,
    wall_top_deg: 26.0,
    clip_top: -300.0,
    floor_front: 145.0,
    floor_sag: 8.0,
    arc_top_deg: -24.0,
    arc_zero_deg: 4.0,
    speed: vec2(0.0, -246.0),
    speed_cap: 74.0,
    gear_cap: 150.0,
    gear_strip: 110.0,
    value_cap: 28.0,
    value_off: 16.0,
    hills: Rect {
        min: vec2(-596.0, -152.0),
        max: vec2(-224.0, 18.0),
    },
    logo: Rect {
        min: vec2(-120.0, 174.0),
        max: vec2(120.0, 230.0),
    },
    plate: Rect {
        min: vec2(-720.0, -320.0),
        max: vec2(720.0, 240.0),
    },
};

/// The measured stretch of the 0–2,000 rpm band against one 2,000 rpm step (`RESEARCH.md`, real
/// behaviour study item 2).
pub const STRETCH: f32 = 1.4;
/// The dark gap between the limiter's cell and the red band above and below it (degrees: 3 px).
pub const CELL_GAP_DEG: f32 = 0.35;
/// How far the feet of the scale's figures stand above its line.
pub const FIGURE_LIFT: f32 = 10.0;
/// The red end of a car without a shift point starts at this share of the scale's end (measured on
/// the GT 63: at the 7,000 tick of 8,000).
pub const RED_SHARE: f32 = 0.875;
/// The lowest angle the torque and power values ride down to (degrees, − above): below it a
/// four-digit value would leave the envelope, so it waits there for the fill.
pub const VALUE_LOW_DEG: f32 = -18.5;
/// The same for a value of up to three digits, which rides further down with the fill.
pub const VALUE_LOW_DEG_3: f32 = -9.5;
/// Below this maximum rpm the packet is treated as corrupt and the scale ends at 8.
pub const MIN_SANE_MAX: f32 = 1500.0;

impl Geom {
    /// The point at radius `r` and angle `deg` on side `sgn` (−1 left, +1 right).
    #[must_use]
    pub fn at(&self, r: f32, deg: f32, sgn: f32) -> Vec2 {
        let a = deg.to_radians();
        vec2(self.vp.x + sgn * r * a.cos(), self.vp.y + r * a.sin())
    }

    /// The radius on the rev scale for scale fraction `s` (0 at the mesh, 1 at the end).
    #[must_use]
    pub fn radius(&self, s: f32) -> f32 {
        self.r_mesh + s.clamp(0.0, 1.0) * (self.r_end - self.r_mesh)
    }

    /// The angle (degrees, − above) where the circle of radius `r` meets the top clip.
    #[must_use]
    pub fn top_deg(&self, r: f32) -> f32 {
        let s = ((self.vp.y - self.clip_top) / r.max(1.0)).min(1.0);
        -s.asin().to_degrees()
    }

    /// The outer radius of the red band at `ang` degrees when its inner edge is at `r_limit`: a
    /// crescent that opens from the walls' top tip and fills the slot to the rim from just above
    /// the horizontal down.
    #[must_use]
    pub fn band_outer(&self, ang: f32, r_limit: f32) -> f32 {
        let t = (ang + self.wall_top_deg) / (self.floor_deg + self.wall_top_deg).max(1.0);
        r_limit + (self.r_rim - r_limit).max(0.0) * (1.7 * t).clamp(0.0, 1.0).powf(0.7)
    }

    /// What the tunnel's picture fills of the plate it is mapped to: its ink (the frame's rim, the
    /// arc rails, the floor) and a few pixels to spare. Every pixel more costs time for nothing.
    #[must_use]
    pub fn relief(&self) -> Rect {
        let floor = self.vp.y + self.r_frame * self.floor_deg.to_radians().sin();
        let half = self.r_arc + 6.0;
        Rect::from_points(vec2(-half, self.clip_top - 2.0), vec2(half, floor + 5.0))
    }

    /// The half-width of the floor's front edge.
    #[must_use]
    pub fn floor_half(&self) -> f32 {
        (self.floor_front - self.vp.y) / self.floor_deg.to_radians().tan()
    }

    /// The x range (both positive, distance from the vanishing point's x) of the row at height
    /// `dy` below the vanishing point that lies inside the wedge between the angles `lo` and `hi`
    /// (degrees) and the radii `r0` and `r1`. `None` when the row misses it.
    #[must_use]
    pub fn wedge_row(dy: f32, lo: f32, hi: f32, r0: f32, r1: f32) -> Option<(f32, f32)> {
        if dy.abs() >= r1 {
            return None;
        }
        let (tl, th) = (lo.to_radians().tan(), hi.to_radians().tan());
        // The angle of (x, dy) is atan(dy / x): it falls as x grows when dy > 0, rises when dy < 0.
        let (mut a, mut b) = (0.0_f32, f32::MAX);
        if dy > 0.0 {
            if th <= 0.0 {
                return None;
            }
            a = a.max(dy / th);
            if tl > 0.0 {
                b = b.min(dy / tl);
            }
        } else if dy < 0.0 {
            if tl >= 0.0 {
                return None;
            }
            a = a.max(dy / tl);
            if th < 0.0 {
                b = b.min(dy / th);
            }
        } else if lo > 0.0 || hi < 0.0 {
            return None;
        }
        a = a.max((r0 * r0 - dy * dy).max(0.0).sqrt());
        b = b.min((r1 * r1 - dy * dy).sqrt());
        (b > a + 0.5).then_some((a, b))
    }
}

/// The rev scale for one car: its end (thousands of rpm), its labels and the map from rpm to
/// scale fraction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RevScale {
    /// The scale's end in thousands of rpm.
    pub end: u32,
    /// Labelled values (thousands), first `count` used.
    pub labels: [u32; 12],
    /// How many labels.
    pub count: usize,
    /// Minor ticks every this many rpm.
    pub minor: f32,
    /// The limiter the scale was made for (rpm).
    pub limit: f32,
}

impl RevScale {
    /// The scale for a car whose limiter is `max_rpm`. A corrupt maximum (under 1,500) gives the
    /// real display's 8.
    #[must_use]
    pub fn new(max_rpm: f32) -> Self {
        let max = if max_rpm.is_finite() && max_rpm >= MIN_SANE_MAX {
            max_rpm
        } else {
            8000.0
        };
        let end = ((max / 1000.0).ceil() as u32).clamp(2, 30);
        let step = match end {
            0..=12 => 2,
            13..=20 => 4,
            _ => 5,
        };
        let mut labels = [0_u32; 12];
        let mut count = 0;
        let mut push = |v: u32| {
            if count < labels.len() {
                labels[count] = v;
                count += 1;
            }
        };
        push(0);
        // Above 20 the first thousand is too short for a figure of its own.
        if end <= 20 {
            push(1);
        }
        let mut v = 2;
        // Every `step` from 2; a label closer to the end than 0.7 of a step gives way to it.
        while v + 1 < end {
            if (end - v) as f32 >= (0.7 * step as f32).max(1.5) {
                push(v);
            }
            v += step;
        }
        if end > 1 {
            push(end);
        }
        let minor = if end <= 12 { 500.0 } else { 1000.0 };
        Self {
            end,
            labels,
            count,
            minor,
            limit: max,
        }
    }

    /// The labels in use.
    #[must_use]
    pub fn labels(&self) -> &[u32] {
        &self.labels[..self.count]
    }

    /// The scale fraction (0..=1) of `rpm`: the 0–2,000 band stretched by [`STRETCH`].
    #[must_use]
    pub fn fraction(&self, rpm: f32) -> f32 {
        let rpm = if rpm.is_finite() { rpm.max(0.0) } else { 0.0 };
        let u = |r: f32| {
            if r <= 2000.0 {
                STRETCH * r / 2000.0
            } else {
                STRETCH + (r - 2000.0) / 2000.0
            }
        };
        let span = u(self.end as f32 * 1000.0).max(1e-3);
        (u(rpm) / span).clamp(0.0, 1.0)
    }

    /// The red gate's start in rpm.
    #[must_use]
    pub fn red_rpm(&self) -> f32 {
        // Never above 97% of the limiter: a limiter just past a full thousand, up to about 6,100 rpm,
        // would otherwise put the gate past the rpm the engine can reach.
        (RED_SHARE * self.end as f32 * 1000.0).min(0.97 * self.limit)
    }
}

/// The scale's red end when the shift point stands `long` px from the last tick: how far off that
/// tick's middle the thin line stops (`hair` with a tick at each end), and how many of its three
/// strokes are drawn: the last tick, the line, the shift point's own tick. Two ticks within 12 px
/// read as an H, so there the line runs into the last tick alone: the red zone shows on every car
/// (RL15). A line under 5 px would only thicken that tick.
#[must_use]
pub fn red_end(long: f32, hair: f32) -> (f32, usize) {
    if long > 12.0 {
        (hair, 3)
    } else {
        (0.0, if long >= 5.0 { 2 } else { 1 })
    }
}

/// Torque in N·m from power and engine speed, τ = P · 60 / (2π · rpm), with rpm held at least at
/// `floor_rpm` (the idle, or 500) so a stalled engine never divides by zero.
#[must_use]
pub fn torque_from_power(power_w: f32, rpm: f32, floor_rpm: f32) -> f32 {
    let p = if power_w.is_finite() { power_w.max(0.0) } else { 0.0 };
    let n = rpm.max(floor_rpm).max(500.0);
    p * 60.0 / (std::f32::consts::TAU * n)
}

/// A clean scale top: `value` rounded up to the next 100 (to 50 under 300).
#[must_use]
pub fn clean_top(value: f32) -> f32 {
    let v = if value.is_finite() { value.max(1.0) } else { 1.0 };
    let step = if v < 300.0 { 50.0 } else { 100.0 };
    (v / step).ceil() * step
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_stays_inside_the_cockpit_envelope() {
        let g = COCKPIT;
        let env = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
        for sgn in [-1.0, 1.0] {
            for deg in [g.arc_top_deg, 0.0, g.arc_zero_deg] {
                let p = g.at(g.r_arc + 36.0, deg, sgn);
                assert!(env.contains(p), "arc label at {deg}° = {p:?}");
            }
            let tip = g.at(g.r_end, -g.wall_top_deg, sgn);
            assert!(tip.y > g.clip_top, "wall tip {tip:?}");
        }
        assert!(g.speed.y - g.speed_cap * 0.7 > env.min.y);
        assert!(env.contains(g.logo.min) && env.contains(g.logo.max));
        assert!(g.floor_front + g.floor_sag < g.logo.min.y);
        assert!(g.hills.min.x >= env.min.x && g.hills.max.x <= -g.r_mesh);
        // Four-digit power fits outboard of the arc at its live-value angle (4 tabular cells).
        // The value rides the fill between the top tip and VALUE_LOW_DEG.
        for (deg, cells) in [(g.arc_top_deg, 4.0), (VALUE_LOW_DEG, 4.0), (VALUE_LOW_DEG_3, 3.0)] {
            let value_end = g.at(g.r_arc + g.value_off, deg, -1.0).x - cells * 0.6 * g.value_cap / 0.7;
            assert!(value_end >= env.min.x, "{cells} digits at {deg}° reach {value_end}");
        }
    }

    /// The box (width, height) of the limiter's cell when the limiter stands at radius `r_limit`.
    fn cell_box(g: &Geom, r_limit: f32) -> Vec2 {
        let (a, b) = (g.cell_deg.0.to_radians(), g.cell_deg.1.to_radians());
        let far = r_limit + g.cell_w;
        vec2(far * a.cos() - r_limit * b.cos(), far * b.sin() - r_limit * a.sin())
    }

    /// The limiters the rev-limiter law names for its tests (RL15).
    const LAWS_LIMITERS: [f32; 8] = [4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 18_000.0, 22_000.0];

    #[test]
    fn rl15_the_red_end_and_the_limiter_mark_stand_at_the_cars_own_revs() {
        let g = COCKPIT;
        for max in LAWS_LIMITERS {
            let s = RevScale::new(max);
            let place = |rpm: f32| g.radius(s.fraction(rpm));
            let mark = place(max);
            // From the earliest shift point the OSD offers to one just under the limiter.
            for share in [0.80, 0.97, 0.995] {
                let red = place(share * max);
                assert!(
                    g.r_mesh < red && red < mark,
                    "limiter {max}, shift {share}: {red} and {mark}"
                );
            }
            // At the scale's end only where the limiter is a full thousand, never rounded up to it.
            let short = s.end as f32 * 1000.0 - max;
            assert_eq!(
                mark < g.r_end - 0.5,
                short > 1.0,
                "limiter {max}: the mark stands at {mark}"
            );
        }
    }

    #[test]
    fn rl15_the_red_zone_shows_on_every_car() {
        let g = COCKPIT;
        // Half of the last tick's width covers this much of the zone.
        const HALF_TICK: f32 = 2.5;
        for max in LAWS_LIMITERS {
            let s = RevScale::new(max);
            // The game's own shift point, then the earliest one the OSD offers.
            for (share, least) in [(0.97, 4.0), (0.80, 20.0)] {
                let long = g.r_end - g.radius(s.fraction(share * max));
                let (gap, strokes) = red_end(long, 5.0);
                let line = long - gap.max(HALF_TICK);
                assert!(
                    line >= least,
                    "limiter {max}, shift {share}: {line} px of red line are left of {long}"
                );
                // Never two ticks close enough to read as an H.
                let own_tick = usize::from(long > 12.0);
                assert_eq!(strokes, 2 + own_tick, "limiter {max}, shift {share}: {long} px");
            }
        }
        // Both forms exist among the law's cars.
        let form = |max: f32| red_end(g.r_end - g.radius(RevScale::new(max).fraction(0.97 * max)), 5.0).1;
        assert_eq!((form(8700.0), form(7000.0)), (3, 2));
        // A shift point on the last tick itself: that tick alone, and never a line past it.
        for long in [0.0, 2.0, 4.9] {
            assert_eq!(red_end(long, 5.0), (0.0, 1));
        }
    }

    #[test]
    fn rl13_the_limiter_cell_is_small_and_never_reaches_the_rim() {
        let g = COCKPIT;
        // From the lowest limiter a scale can carry to the scale's end.
        for r in [g.r_mesh, 380.0, 505.0, 549.0, g.r_end] {
            let size = cell_box(&g, r);
            // 42 px is the law; 4 are left for the anti-aliased edge.
            assert!(size.x <= 38.0 && size.y <= 38.0, "limiter at r {r}: {size:?}");
            assert!(size.x > 20.0 && size.y > 8.0, "limiter at r {r}: {size:?}");
            assert!(
                r + g.cell_w <= g.r_rim - 3.0,
                "limiter at r {r}: the cell reaches the rim"
            );
        }
        // The ring clears the mesh, the rim's light the scale's end and the top clip. (It lies on the
        // frame's own line, which takes its colour.)
        assert!(g.r_ring + g.mouth_w < g.r_mesh);
        assert!(g.r_rim > g.r_end && g.at(g.r_rim + g.mouth_w, -g.rim_top_deg, 1.0).y > g.clip_top);
    }

    #[test]
    fn the_cell_covers_the_scale_line_and_clears_the_last_figure() {
        let g = COCKPIT;
        assert!(g.cell_deg.0 < g.scale_deg && g.scale_deg < g.cell_deg.1);
        for max in LAWS_LIMITERS.into_iter().chain([8100.0]) {
            let cell = g.radius(RevScale::new(max).fraction(max)) + g.cell_w;
            // Where the cell reaches under the figure, whose feet are the lowest there.
            let under = cell.min(g.r_end - 10.0);
            let top = g.at(under, g.cell_deg.0 - CELL_GAP_DEG, 1.0).y;
            let feet = g.at(g.r_end, g.scale_deg, 1.0).y - FIGURE_LIFT;
            assert!(
                top >= feet + 2.0,
                "limiter {max}: the cell starts at {top}, the figure ends at {feet}"
            );
        }
    }

    #[test]
    fn the_red_band_opens_from_the_walls_tip_to_the_rim() {
        let g = COCKPIT;
        for r in [505.0, 549.0, g.r_end] {
            assert!((g.band_outer(-g.wall_top_deg, r) - r).abs() < 1e-3);
            assert!((g.band_outer(g.scale_deg, r) - g.r_rim).abs() < 1e-3);
            assert!((g.band_outer(g.floor_deg, r) - g.r_rim).abs() < 1e-3);
            let mut last = r;
            for i in 0..=20 {
                let now = g.band_outer(-g.wall_top_deg + 1.5 * i as f32, r);
                assert!(now >= last && now <= g.r_rim + 1e-3);
                last = now;
            }
        }
    }

    #[test]
    fn the_red_gate_is_always_reachable() {
        // From an electric car's low limiter to a V12's: the gate starts under the limiter.
        for max in [
            1500.0, 2000.0, 4500.0, 5700.0, 6500.0, 7000.0, 8000.0, 8700.0, 9500.0, 12_000.0, 20_000.0,
        ] {
            let s = RevScale::new(max);
            assert!(s.red_rpm() < max, "max {max}: gate at {}", s.red_rpm());
            assert!(s.red_rpm() > 0.8 * max, "max {max}: gate at {}", s.red_rpm());
        }
    }

    #[test]
    fn the_scale_map_matches_the_measured_photo() {
        let s = RevScale::new(8000.0);
        assert_eq!(s.end, 8);
        assert_eq!(s.labels(), &[0, 1, 2, 4, 6, 8]);
        // 0–1 and 1–2 take the same share; a 2,000 step after that is 1/1.4 of the 0–2,000 band.
        let a = s.fraction(1000.0);
        let b = s.fraction(2000.0) - a;
        assert!((a - b).abs() < 1e-5);
        let step = s.fraction(4000.0) - s.fraction(2000.0);
        assert!((s.fraction(2000.0) / step - STRETCH).abs() < 1e-4);
        assert!((s.red_rpm() - 7000.0).abs() < 0.5);
        // Idle 750 stands just inside 1, as every real idle photo shows.
        assert!(s.fraction(750.0) < s.fraction(1000.0));
        assert!(s.fraction(750.0) > 0.08);
    }

    #[test]
    fn extreme_cars_keep_labels_apart_and_numbers_finite() {
        for (max, end, labels) in [
            (5000.0, 5, &[0, 1, 2, 5][..]),
            (7000.0, 7, &[0, 1, 2, 4, 7][..]),
            (8700.0, 9, &[0, 1, 2, 4, 6, 9][..]),
            (12000.0, 12, &[0, 1, 2, 4, 6, 8, 10, 12][..]),
            (13500.0, 14, &[0, 1, 2, 6, 10, 14][..]),
            (4500.0, 5, &[0, 1, 2, 5][..]),
            (7050.0, 8, &[0, 1, 2, 4, 6, 8][..]),
            (9500.0, 10, &[0, 1, 2, 4, 6, 8, 10][..]),
            (18000.0, 18, &[0, 1, 2, 6, 10, 14, 18][..]),
            (20000.0, 20, &[0, 1, 2, 6, 10, 14, 20][..]),
            (22000.0, 22, &[0, 2, 7, 12, 17, 22][..]),
            (29500.0, 30, &[0, 2, 7, 12, 17, 22, 30][..]),
            (0.0, 8, &[0, 1, 2, 4, 6, 8][..]),
            (f32::NAN, 8, &[0, 1, 2, 4, 6, 8][..]),
        ] {
            let s = RevScale::new(max);
            assert_eq!(s.end, end, "max {max}");
            assert_eq!(s.labels(), labels, "max {max}");
            for w in s.labels().windows(2) {
                let gap = s.fraction(w[1] as f32 * 1000.0) - s.fraction(w[0] as f32 * 1000.0);
                assert!(
                    gap * (COCKPIT.r_end - COCKPIT.r_mesh) > 24.0,
                    "labels {w:?} crowd for max {max}"
                );
            }
            for rpm in [0.0, 800.0, max, max * 1.1, f32::INFINITY] {
                let f = s.fraction(rpm);
                assert!(f.is_finite() && (0.0..=1.0).contains(&f));
            }
        }
    }

    #[test]
    fn torque_is_power_over_angular_speed_and_never_divides_by_zero() {
        let t = torque_from_power(77_800.0, 5200.0, 900.0);
        assert!((t - 142.9).abs() < 0.2, "{t}");
        assert_eq!(torque_from_power(0.0, 0.0, 0.0), 0.0);
        assert!(torque_from_power(50_000.0, 0.0, 0.0).is_finite());
        assert_eq!(torque_from_power(f32::NAN, 3000.0, 800.0), 0.0);
    }

    #[test]
    fn wedge_rows_stay_between_their_rays_and_radii() {
        let g = COCKPIT;
        for dy in [-80.0, -10.0, 5.0, 30.0, 90.0] {
            if let Some((a, b)) = Geom::wedge_row(dy, -g.wall_top_deg, g.scale_deg, g.r_mesh, 420.0) {
                for x in [a, b] {
                    let ang = (dy / x).atan().to_degrees();
                    assert!(
                        ang >= -g.wall_top_deg - 0.01 && ang <= g.scale_deg + 0.01,
                        "dy {dy} x {x} at {ang}°"
                    );
                    let r = (x * x + dy * dy).sqrt();
                    assert!(r >= g.r_mesh - 0.01 && r <= 420.01);
                }
            }
        }
        assert!(Geom::wedge_row(500.0, g.scale_deg, g.floor_deg, g.r_mesh, 420.0).is_none());
    }

    #[test]
    fn clean_tops_round_up() {
        assert_eq!(clean_top(536.0), 600.0);
        assert_eq!(clean_top(250.0), 250.0);
        assert_eq!(clean_top(251.0), 300.0);
        assert_eq!(clean_top(f32::NAN), 50.0);
    }
}
