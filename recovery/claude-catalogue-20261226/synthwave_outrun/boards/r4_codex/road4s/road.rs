//! Road motion in the tube's coordinate system. The ray and the scan
//! pair share the same spherical screen boundary. No coordinates for the
//! dashboard mount belong here.
use super::raster::{scan_pair, PITCH};
use super::{cross_lines, curve_shift, depth_at, line_offset, CURVE_DEPTH_M, GRID_FAR_M, GRID_SPACING_M, KAPPA_MAX};
use fh6_kit::math::{finite_or, smoothstep};
use fh6_kit::{vec2, Vec2};

/// A measured clear opening. The hood's horizon is 16 px above centre.
#[derive(Copy, Clone, Debug)]
pub struct Window {
    pub edge: f32,
    pub top: f32,
    pub bottom: f32,
    bow: f32,
    corner: f32,
}

impl Window {
    pub const fn new(hood: bool) -> Self {
        if hood {
            Self {
                edge: 816.,
                top: -156.,
                bottom: 188.,
                bow: 16.,
                corner: 28.,
            }
        } else {
            Self {
                edge: 664.,
                top: -248.,
                bottom: 244.,
                bow: 24.,
                corner: 36.,
            }
        }
    }

    /// Unsigned x at the outermost visible pixel and its tangent slope
    /// -dx/dy, for the right-hand half. The curve in the mould is quadratic.
    /// Invert its y coordinate with the conjugate near the vertical wall.
    fn lower_edge(self, y: f32) -> (f32, f32) {
        let rise = self.bottom - y;
        let width = self.edge - self.corner;
        if rise >= self.bow + self.corner {
            (self.edge, 0.)
        } else if rise <= self.bow {
            let x = width * (rise.max(0.) / self.bow).sqrt();
            (x, width * width / (2. * self.bow * x.max(1e-4)))
        } else {
            let delta = self.bow + self.corner - rise;
            let a = self.corner - 4.;
            let d = (a * a - (self.corner - 8.) * delta).max(0.).sqrt();
            let t = delta / (a + d);
            (self.edge - self.corner * t * t, self.corner * t / d)
        }
    }

    pub fn width_at(self, y: f32) -> f32 {
        self.lower_edge(y).0
    }

    /// The curved end of a scan field. Split only the narrow bows from
    /// the rectangular field so that the long straight sides stay cheap.
    pub fn end_arc(self, lower: bool) -> [Vec2; 29] {
        std::array::from_fn(|i| {
            let k = i.abs_diff(14);
            let (x, rise) = if k <= 8 {
                let t = k as f32 / 8.;
                ((self.edge - self.corner) * t, self.bow * t * t)
            } else {
                let t = (14 - k) as f32 / 6.;
                (
                    self.edge - self.corner * t * t,
                    self.bow + 8. * t * (1. - t) + self.corner * (1. - t).powi(2),
                )
            };
            vec2(
                if i < 14 { -x } else { x },
                if lower { self.bottom - rise } else { self.top + rise },
            )
        })
    }

    /// Test using height on the broad lower arc, so that the ray through
    /// the centre meets the true apex without an ill-conditioned square root.
    fn inside(self, p: Vec2) -> bool {
        if p.y >= self.bottom - self.bow {
            p.y < self.bottom - self.bow * (p.x / (self.edge - self.corner)).powi(2)
        } else {
            p.x.abs() < self.width_at(p.y)
        }
    }

    /// Return the boundary point and outward unit normal, for exactly one
    /// entry or exit of a continuous stroke. An invisible segment has none.
    pub fn crossing(self, start: Vec2, end: Vec2) -> Option<Contact> {
        let a = self.inside(start);
        let b = self.inside(end);
        if a == b {
            return None;
        }
        let (inner, outer) = if a { (start, end) } else { (end, start) };
        let dir = outer - inner;
        let mut lo = 0.;
        let mut hi = 1.;
        for _ in 0..16 {
            let split = (lo + hi) * 0.5;
            if self.inside(inner + dir * split) {
                lo = split;
            } else {
                hi = split;
            }
        }
        let at = inner + dir * ((lo + hi) * 0.5);
        let normal = if at.y >= self.bottom - self.bow {
            vec2(2. * self.bow * at.x / (self.edge - self.corner).powi(2), 1.)
        } else {
            vec2(at.x.signum(), self.lower_edge(at.y).1)
        };
        Some(Contact {
            at,
            normal: normal * (1. / normal.x.hypot(normal.y)),
            outward: dir,
        })
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Contact {
    pub at: Vec2,
    pub normal: Vec2,
    pub outward: Vec2,
}

/// Adjacent rays on the drawing are half a pixel apart for every pixel
/// below the horizon. The bend is the projection of the car's own path.
/// Do not grow the far offset beyond the shared 40 m limit.
pub fn lane(k: i32, y: f32, bend: f32) -> Vec2 {
    let curvature = finite_or(bend, 0.).clamp(-KAPPA_MAX, KAPPA_MAX);
    let shift = curve_shift(curvature, depth_at(y).min(CURVE_DEPTH_M));
    vec2(k as f32 * 0.5 * y + shift, y)
}

/// The pixel grid should not blink between a moving road and its average
/// when a slow frame is followed by a quick one. Remember the longest
/// recent interval. Lose contrast immediately before the lines can move
/// backwards, then let the detail return as the frame rate settles.
/// This changes brightness alone. Travel still uses each actual interval.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cadence {
    interval: f32,
    hold: f32,
}

impl Cadence {
    pub fn contrast(&mut self, velocity: f32, dt: f32) -> f32 {
        const FRAME: f32 = 1. / 60.;
        let dt = finite_or(dt, 0.);
        if dt <= 0. {
            // A snap on a new car, race or stream starts a new history.
            *self = Self::default();
        } else if dt >= self.interval {
            self.interval = dt;
            self.hold = 0.10;
        } else {
            // Only the portion after the hold contributes to recovery.
            // Drop one 60 Hz frame of history per eighth of a second.
            let tail = (dt - self.hold).max(0.);
            self.hold = (self.hold - dt).max(0.);
            self.interval = (self.interval - tail * FRAME / 0.125).max(dt);
        }
        moving_contrast(velocity, self.interval)
    }
}

/// The road crosses a quarter of a grid space per frame at 60 m/s
/// on a 60 Hz tube. Fade the periodic part into the mean by half a
/// period per displayed frame, before sampling could reverse its motion.
pub fn moving_contrast(velocity: f32, dt: f32) -> f32 {
    let step = finite_or(dt, 0.).max(1. / 60.) * finite_or(velocity, 0.).abs();
    1. - smoothstep(0.25, 0.50, step / GRID_SPACING_M)
}

/// Brightness by scan. Four-pixel scans bracket the centre of a moving
/// line. Combine far lines first to avoid overdrawing one bright stripe
/// where several depths project to the same row.
pub const ROWS: usize = 62;
/// The paint starts on an edge of the raster. Keep the nearest line
/// until its last half scan has left the visible opening.
pub fn road_scans(distance: f32, contrast: f32, bottom: f32) -> [f32; ROWS] {
    let mut depths = [0.; super::super::MAX_CROSS];
    let n = cross_lines(distance, bottom + PITCH * 0.5, &mut depths);
    scans(&depths[..n], contrast, bottom)
}

fn scans(depths: &[f32], contrast: f32, bottom: f32) -> [f32; ROWS] {
    let mut pixels = [0_f32; ROWS];
    for &z in depths {
        let mid = line_offset(z);
        if !(0.0..bottom + PITCH * 0.5).contains(&mid) {
            continue;
        }
        // Each rectangle covers [y, y + PITCH]. Put its centre at
        // the projected point on the road.
        for (y, share) in scan_pair(mid - PITCH * 0.5) {
            let n = (y / PITCH) as usize;
            if n < ROWS && (0.0..bottom).contains(&y) {
                pixels[n] += share;
            }
        }
    }
    let contrast = finite_or(contrast, 0.).clamp(0., 1.);
    for (i, power) in pixels.iter_mut().enumerate() {
        let top = i as f32 * PITCH;
        if top >= bottom {
            break;
        }
        let near = smoothstep(0., 0.35, (top + 0.5 * PITCH) / bottom);
        let edge = |y| depth_at(y).min(GRID_FAR_M);
        let density = ((edge(top) - edge(top + PITCH)) / GRID_SPACING_M).min(1.);
        *power = near * (density * (1. - contrast) + power.min(1.) * contrast);
    }
    pixels
}

/// Visit the continuous stretches of one lane inside the bowed screen.
/// Both the last visible point and the contact use the same intersection.
/// A bend can leave the glass and come back. Never join those stretches.
pub fn trace(window: Window, index: i32, bend: f32, mut stroke: impl FnMut(&[Vec2]), mut contact: impl FnMut(Contact)) {
    let mut points = [Vec2::ZERO; ROWS + 2];
    let start = lane(index, 0., bend);
    points[0] = start;
    let mut len = 1;
    let mut previous = start;
    let mut visible = true;
    let last = (window.bottom / PITCH) as usize;
    debug_assert!(last < ROWS);
    // With a straight wheel there is one exact chord from the
    // vanishing point to the boundary. Do not tessellate that line.
    if bend == 0. {
        if let Some(at) = window.crossing(start, lane(index, window.bottom, 0.)) {
            stroke(&[start, at.at]);
            contact(at);
        }
        return;
    }
    for i in 1..=last {
        let next = lane(index, i as f32 * PITCH, bend);
        if let Some(hit) = window.crossing(previous, next) {
            contact(hit);
            if visible {
                points[len] = hit.at;
                stroke(&points[..=len]);
                len = 0;
            } else {
                points[0] = hit.at;
                len = 1;
            }
            visible = !visible;
        }
        if visible {
            points[len] = next;
            len += 1;
        }
        previous = next;
    }
    debug_assert!(!visible && len == 0);
}

/// Keep both contacts. Bound screen-space distance to the finite
/// stroke, including after steering turns a lane almost horizontal.
/// The projection must also fall between the ends of the chord.
pub fn chords<'a>(points: &[Vec2], out: &'a mut [Vec2; ROWS + 2]) -> &'a [Vec2] {
    debug_assert!(points.len() >= 2 && points.len() <= out.len());
    let mut count = 1;
    let mut anchor = 0;
    out[0] = points[0];
    for i in 2..points.len() {
        let a = points[anchor];
        let d = points[i] - a;
        let len2 = d.x * d.x + d.y * d.y;
        let limit = 0.20 * 0.20 * len2;
        if points[anchor + 1..i].iter().any(|&v| {
            let e = v - a;
            let along = d.x * e.x + d.y * e.y;
            let cross = d.y * e.x - d.x * e.y;
            along < 0. || along > len2 || cross * cross > limit
        }) {
            anchor = i - 1;
            out[count] = points[anchor];
            count += 1;
        }
    }
    out[count] = points[points.len() - 1];
    &out[..=count]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rail_matches_the_bow_the_moulded_corner_and_the_vertical_wall() {
        for hood in [false, true] {
            let w = Window::new(hood);
            assert_eq!(w.bottom - w.top, if hood { 344. } else { 492. });
            for i in 0..=160 {
                let t = i as f32 / 160.;
                let dy = w.bow + 8. * t * (1. - t) + w.corner * t * t;
                let x = w.edge - w.corner * (1. - t).powi(2);
                assert!((w.width_at(w.bottom - dy) - x).abs() < 0.002);
                let y = w.bottom - w.bow * t * t;
                assert!((w.width_at(y) - (w.edge - w.corner) * t).abs() < 0.025);
            }
            assert_eq!(w.width_at(0.), w.edge);
        }
    }

    fn contacts(w: Window, k: i32, bend: f32) -> Vec<Contact> {
        let mut contacts = Vec::new();
        let mut start = lane(k, 0., bend);
        for i in 1..=(w.bottom / PITCH) as usize {
            let end = lane(k, i as f32 * PITCH, bend);
            if let Some(hit) = w.crossing(start, end) {
                contacts.push(hit);
            }
            start = end;
        }
        contacts
    }

    #[test]
    fn one_contact_per_straight_ray_including_the_two_lower_corners() {
        for hood in [false, true] {
            let w = Window::new(hood);
            for k in -16..=16 {
                let hits = contacts(w, k, 0.);
                assert_eq!(hits.len(), 1, "lane {k} hood {hood}");
                let hit = hits[0];
                assert!((hit.at.x - lane(k, hit.at.y, 0.).x).abs() < 0.001);
                let clipped = w.crossing(hit.at - hit.outward, hit.at + hit.outward);
                assert!(clipped.is_some());
                assert!(hit.normal.x * hit.outward.x + hit.normal.y * hit.outward.y > 0.);
                assert!((hit.normal.x.hypot(hit.normal.y) - 1.).abs() < 1e-5);
                if let Some((x, y)) = match (hood, k.abs()) {
                    (false, 16) => Some((664., 83.)),
                    (false, 7) => Some((663.70, 189.63)),
                    (false, 6) => Some((645.90, 215.30)),
                    (false, 5) => Some((561.96, 224.78)),
                    (true, 16) => Some((816., 102.)),
                    (true, 10) => Some((809.95, 161.99)),
                    (true, 7) => Some((623., 178.)),
                    (_, 0) => Some((0., w.bottom)),
                    _ => None,
                } {
                    assert!((hit.at.x.abs() - x).abs() < 0.015 && (hit.at.y - y).abs() < 0.015);
                }
            }
        }
    }

    #[test]
    fn bends_do_not_invent_a_second_exit_or_miss_an_entry() {
        for hood in [false, true] {
            let w = Window::new(hood);
            for step in -35..=35 {
                let bend = step as f32 * 0.001;
                for k in -16..=16 {
                    let hits = contacts(w, k, bend);
                    let mirrors = contacts(w, -k, -bend);
                    // All rays start inside and finish outside. A tight
                    // bend can leave, come back and leave once more.
                    assert!(matches!(hits.len(), 1 | 3));
                    assert_eq!(mirrors.len(), hits.len());
                    for (a, b) in hits.iter().zip(&mirrors) {
                        assert!((a.at.x + b.at.x).abs() < 0.01 && (a.at.y - b.at.y).abs() < 0.01);
                        assert!(a.normal.x * a.outward.x + a.normal.y * a.outward.y > 0.);
                        assert!(a.at.y > 0. && a.at.y <= w.bottom);
                    }
                }
            }
        }
    }

    #[test]
    fn a_near_line_keeps_one_scans_light_when_it_moves() {
        for i in 0..=400 {
            let y = 100. + i as f32 / 100.;
            let rows = scans(&[depth_at(y)], 1., 244.);
            let sum: f32 = rows.iter().sum();
            let centre: f32 = rows.iter().enumerate().map(|(k, v)| (k as f32 + 0.5) * PITCH * v).sum();
            assert!((sum - 1.).abs() < 1e-4);
            assert!((centre - y).abs() < 0.001);
        }
    }

    #[test]
    fn the_last_scan_loses_light_continuously_at_the_lower_edge() {
        for hood in [false, true] {
            let bottom = Window::new(hood).bottom;
            let last = (bottom / PITCH) as usize - 1;
            for i in 0..=400 {
                let share = i as f32 / 400.;
                let mid = bottom + (share - 0.5) * PITCH;
                let distance = 2. * GRID_SPACING_M - depth_at(mid);
                let rows = road_scans(distance, 1., bottom);
                assert!((rows[last] - (1. - share)).abs() < 0.0001, "{hood} {i}");
                assert!(rows[last + 1..].iter().all(|v| *v == 0.));
            }
            // No stationary glow in front of the first possible scan.
            let field = road_scans(0., 0., bottom);
            assert_eq!(field[..2], [0., 0.]);
        }
    }

    #[test]
    fn alternating_frame_lengths_do_not_blink_the_road_at_twenty_hertz() {
        for v in [60., -60., 72.] {
            let mut clock = Cadence::default();
            let mut position = 0.;
            let mut field = None;
            for dt in [1. / 30., 1. / 60.].into_iter().cycle().take(40) {
                position += dt * v;
                let contrast = clock.contrast(v, dt);
                assert_eq!(contrast, 0.);
                let scan = road_scans(position, contrast, 244.);
                assert_eq!(*field.get_or_insert(scan), scan);
            }
        }
    }

    #[test]
    fn slow_frame_damps_immediately_then_releases_in_time_and_resets_on_a_snap() {
        for hz in [60., 90., 120., 240.] {
            let dt = 1. / hz;
            let mut clock = Cadence::default();
            assert_eq!(clock.contrast(60., dt), 1.);
            assert_eq!(clock.contrast(60., 1. / 30.), 0.);
            let mut last = 0.;
            for i in 1..=(hz as usize / 4) {
                let current = clock.contrast(60., dt);
                if (i as f32) * dt <= 0.099 {
                    assert_eq!(current, 0.);
                }
                assert!(current >= last && current - last <= 13. * dt);
                last = current;
            }
            assert_eq!(last, 1.);
            assert_eq!(clock.contrast(60., 1. / 30.), 0.);
            assert_eq!(clock.contrast(60., 0.), 1.);
            assert_eq!(clock.contrast(60., dt), 1.);
        }
    }

    #[test]
    fn cadence_never_restores_an_aliased_line_or_dims_stopped_traffic() {
        let mut clock = Cadence::default();
        for dt in [1. / 144., 1. / 30., 0.023, 0.051, 1. / 60., 1. / 20., 0.011] {
            for speed in [0., 25., 45., 70., 111., -84., 125.] {
                let actual = clock.contrast(speed, dt);
                assert!((0.0..=moving_contrast(speed, dt)).contains(&actual));
                if speed == 0. {
                    assert_eq!(actual, 1.);
                }
            }
        }
    }

    #[test]
    fn fast_travel_fades_to_a_stationary_field_before_the_grid_can_reverse() {
        for (dt, limit) in [(1. / 60., 120.), (1. / 120., 120.), (1. / 30., 60.)] {
            assert_eq!(moving_contrast(0., dt), 1.);
            assert!((moving_contrast(limit * 0.5, dt) - 1.).abs() < 1e-5);
            assert!((moving_contrast(limit * 0.75, dt) - 0.5).abs() < 1e-5);
            assert_eq!(moving_contrast(-limit, dt), 0.);
            let mut zs = [0.; 32];
            let n = cross_lines(0., 244., &mut zs);
            let a = scans(&zs[..n], moving_contrast(limit, dt), 244.);
            assert!(a[35] > 0.);
            let n = cross_lines(2., 244., &mut zs);
            let b = scans(&zs[..n], moving_contrast(limit, dt), 244.);
            assert_eq!(a, b);
            assert!(a.into_iter().all(|power| (0.0..=1.0).contains(&power)));
        }
    }

    #[test]
    fn the_live_strokes_end_at_each_real_crossing_and_never_bridge_daylight() {
        for hood in [false, true] {
            let window = Window::new(hood);
            for b in -35..=35 {
                let bend = b as f32 * 0.001;
                for k in -16..=16 {
                    let expected = contacts(window, k, bend);
                    let mut ends = Vec::new();
                    let mut found = Vec::new();
                    trace(
                        window,
                        k,
                        bend,
                        |pts| {
                            assert!(pts.len() >= 2);
                            if pts[0].y > 0. {
                                ends.push(pts[0]);
                            }
                            ends.push(pts[pts.len() - 1]);
                            for ab in pts.windows(2) {
                                assert!(ab[1].y >= ab[0].y);
                                let mid = (ab[0] + ab[1]) * 0.5;
                                assert!(mid.x.abs() <= window.width_at(mid.y) + 0.05 || mid.y > window.bottom - 0.001);
                            }
                            if b == 0 {
                                assert_eq!(pts.len(), 2);
                            }
                        },
                        |c| found.push(c.at),
                    );
                    assert_eq!(found, ends);
                    assert_eq!(expected.len(), found.len());
                    for (at, e) in found.iter().zip(&expected) {
                        let delta = *at - e.at;
                        assert!(delta.x.hypot(delta.y) < 0.025);
                    }
                }
            }
        }
    }

    #[test]
    fn simplifying_a_ray_preserves_the_tip_and_each_scan_to_a_fifth_pixel() {
        let mut scratch = [Vec2::ZERO; ROWS + 2];
        for hood in [false, true] {
            for bend in -35..=35 {
                let mut raw = 0;
                let mut kept = 0;
                for k in -16..=16 {
                    trace(
                        Window::new(hood),
                        k,
                        bend as f32 / 1000.,
                        |pts| {
                            let fitted = chords(pts, &mut scratch);
                            raw += pts.len();
                            kept += fitted.len();
                            assert_eq!(pts[0], fitted[0]);
                            assert_eq!(pts.last(), fitted.last());
                            for p in pts {
                                let span = fitted.windows(2).find(|s| s[0].y <= p.y && p.y <= s[1].y).unwrap();
                                let diff = span[1] - span[0];
                                let delta = *p - span[0];
                                let len2 = diff.x * diff.x + diff.y * diff.y;
                                let t = (delta.x * diff.x + delta.y * diff.y) / len2.max(1e-8);
                                let error = delta - diff * t.clamp(0., 1.);
                                assert!(
                                    error.x.hypot(error.y) < 0.201,
                                    "error {:?} at {:?} on {:?}",
                                    error,
                                    p,
                                    span
                                );
                            }
                        },
                        |_| {},
                    );
                }
                if bend != 0 {
                    assert!(kept * 2 < raw, "{kept} / {raw}");
                } else {
                    assert_eq!(kept, 66);
                }
            }
        }
    }

    #[test]
    fn the_lit_caps_meet_the_sides_without_backtracking() {
        for hood in [false, true] {
            let w = Window::new(hood);
            let top = w.end_arc(false);
            let base = w.end_arc(true);
            assert_eq!(base[0].x, -w.edge);
            assert_eq!(base[28].x, w.edge);
            assert_eq!(base[14], vec2(0., w.bottom));
            assert_eq!(top[14], vec2(0., w.top));
            for (ab, t) in base.windows(2).zip(top.iter()) {
                assert!(ab[0].x < ab[1].x);
                assert_eq!(ab[0].x, t.x);
                assert!((ab[0].y + t.y - w.bottom - w.top).abs() < 0.001);
                let mid = (ab[0] + ab[1]) * 0.5;
                assert!(mid.x.abs() <= w.width_at(mid.y) + 0.001);
                // Evaluate the distance along the flatter axis near
                // the apex. The chord sits inside the bezel by <0.5 px.
                assert!(mid.x.abs() + 0.5 >= w.width_at(mid.y + 0.5));
            }
        }
    }
}
