//! Geometry for hero parts, computed in Rust (testable) and handed to Blender as plain data.
//!
//! Units are **local 4K px** (the kit's drawing units at user scale 1.0): x right, y **down**,
//! z toward the viewer. Blender receives the numbers unchanged and converts with `PX` (Blender
//! units per px) in [`super::bpy::PARTS`].
//!
//! - **Lathe profiles** ([`Profile`]): `(r, z)` polylines revolved round the part's axis. Bezels,
//!   rings, dial faces, crystals, hub caps, LED caps and counterweights are all lathes. Each
//!   point carries the material slot of the band that starts at it and whether its edge is
//!   sharp, so one bezel can be polished on the chamfer and brushed on the flat.
//! - **Outlines** ([`Outline`]): closed CCW polygons for extruded parts (housings, pods,
//!   surrounds, visors), including a smooth union of circles for binnacle shrouds.
//! - **Meshes** ([`Mesh`]): explicit vertices and faces (needles).
use serde_json::{json, Value};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

/// One profile point: radius and height (px), the material slot of the band from this point to
/// the next, and whether the edge at this point stays sharp in shading.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProfilePoint {
    /// Distance from the axis (px, ≥ 0).
    pub r: f32,
    /// Height above the part's base (px).
    pub z: f32,
    /// Material slot of the band that starts here.
    pub mat: u8,
    /// Keep a crisp edge here (no smoothing across it).
    pub sharp: bool,
}

/// A lathe profile, ordered so the revolved surface faces outward (walk it with the solid on
/// your left in the `(r, z)` plane: inner wall upward, top outward, outer wall downward).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Profile {
    /// The points.
    pub points: Vec<ProfilePoint>,
    /// Fillets waiting for [`Profile::build`]: (point index, radius px).
    pending: Vec<(usize, f32)>,
}

impl Profile {
    /// Starts an empty profile.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a sharp point.
    #[must_use]
    pub fn sharp(mut self, r: f32, z: f32, mat: u8) -> Self {
        self.points.push(ProfilePoint {
            r: r.max(0.0),
            z,
            mat,
            sharp: true,
        });
        self
    }

    /// Appends a point with a fillet of `radius` px (0 keeps it sharp).
    #[must_use]
    pub fn round(self, r: f32, z: f32, mat: u8, radius: f32) -> Self {
        self.with_fillet(r, z, mat, radius)
    }

    fn with_fillet(mut self, r: f32, z: f32, mat: u8, radius: f32) -> Self {
        // The fillet radius rides on `sharp = false` + a pending radius list resolved in `build`.
        self.points.push(ProfilePoint {
            r: r.max(0.0),
            z,
            mat,
            sharp: radius <= 0.0,
        });
        self.pending.push((self.points.len() - 1, radius));
        self
    }

    /// Appends a point of a curve that is already sampled, with or without a crisp edge.
    #[must_use]
    pub fn line(mut self, r: f32, z: f32, mat: u8, sharp: bool) -> Self {
        self.points.push(ProfilePoint {
            r: r.max(0.0),
            z,
            mat,
            sharp,
        });
        self
    }

    /// Resolves the fillets: every point added with [`Profile::round`] is replaced by an arc.
    #[must_use]
    pub fn build(self) -> Profile {
        let mut radii = vec![0.0_f32; self.points.len()];
        for (i, r) in &self.pending {
            if let Some(slot) = radii.get_mut(*i) {
                *slot = *r;
            }
        }
        Profile {
            points: fillet(&self.points, &radii, 6),
            pending: Vec::new(),
        }
    }

    /// The radial and height extents `(r_min, r_max, z_min, z_max)`.
    #[must_use]
    pub fn extents(&self) -> (f32, f32, f32, f32) {
        let mut e = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for p in &self.points {
            e.0 = e.0.min(p.r);
            e.1 = e.1.max(p.r);
            e.2 = e.2.min(p.z);
            e.3 = e.3.max(p.z);
        }
        e
    }

    /// JSON for Blender: `[[r, z, mat, sharp], ...]`.
    #[must_use]
    pub fn to_json(&self) -> Value {
        Value::Array(self.points.iter().map(|p| json!([p.r, p.z, p.mat, p.sharp])).collect())
    }
}

/// Replaces corner `i` by a circular arc of `radii[i]` px (clamped to half the shorter
/// neighbouring segment). End points are never filleted. Arc points take the corner's material
/// and are smooth; the arc's last point keeps the material of the outgoing band.
#[must_use]
pub fn fillet(points: &[ProfilePoint], radii: &[f32], segs_per_quarter: usize) -> Vec<ProfilePoint> {
    let n = points.len();
    let mut out = Vec::with_capacity(n * 4);
    for i in 0..n {
        let b = points[i];
        let rad = radii.get(i).copied().unwrap_or(0.0);
        if i == 0 || i + 1 == n || rad <= 0.0 {
            out.push(b);
            continue;
        }
        let a = points[i - 1];
        let c = points[i + 1];
        let (ux, uz) = (a.r - b.r, a.z - b.z);
        let (vx, vz) = (c.r - b.r, c.z - b.z);
        let (la, lc) = ((ux * ux + uz * uz).sqrt(), (vx * vx + vz * vz).sqrt());
        if la < 1e-4 || lc < 1e-4 {
            out.push(b);
            continue;
        }
        let (ux, uz, vx, vz) = (ux / la, uz / la, vx / lc, vz / lc);
        let cos = (ux * vx + uz * vz).clamp(-1.0, 1.0);
        let theta = cos.acos();
        if theta < 1e-3 || (PI - theta) < 1e-3 {
            out.push(b);
            continue;
        }
        let half = theta * 0.5;
        let mut t = rad / half.tan();
        t = t.min(0.5 * la.min(lc));
        let rho = t * half.tan();
        let (t1r, t1z) = (b.r + ux * t, b.z + uz * t);
        let (t2r, t2z) = (b.r + vx * t, b.z + vz * t);
        let (bx, bz) = (ux + vx, uz + vz);
        let bl = (bx * bx + bz * bz).sqrt().max(1e-6);
        let d = rho / half.sin();
        let (or, oz) = (b.r + bx / bl * d, b.z + bz / bl * d);
        let a1 = (t1z - oz).atan2(t1r - or);
        let a2 = (t2z - oz).atan2(t2r - or);
        let mut sweep = a2 - a1;
        while sweep > PI {
            sweep -= TAU;
        }
        while sweep < -PI {
            sweep += TAU;
        }
        let steps = ((sweep.abs() / (PI * 0.5)) * segs_per_quarter as f32).ceil().max(2.0) as usize;
        for k in 0..=steps {
            let ang = a1 + sweep * k as f32 / steps as f32;
            out.push(ProfilePoint {
                r: (or + rho * ang.cos()).max(0.0),
                z: oz + rho * ang.sin(),
                mat: b.mat,
                sharp: false,
            });
        }
    }
    out
}

/// A machined instrument bezel (all px). Material slots: 0 = the polished inner chamfer, 1 = the
/// brushed top, 2 = the walls (dark, in shadow), 3 = the outer chamfer (knurled or polished).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BezelSpec {
    /// Radius of the opening (where the dial face shows).
    pub r_in: f32,
    /// Outer radius.
    pub r_out: f32,
    /// Height of the top above the dial plane.
    pub height: f32,
    /// How far the inner wall drops below the dial plane (hides the face's edge).
    pub drop: f32,
    /// Width of the polished 45° inner chamfer (the bright ring that reads as "machined").
    pub chamfer_in: f32,
    /// Width of the outer chamfer.
    pub chamfer_out: f32,
    /// Fillet on every machined edge (catches a thin highlight).
    pub fillet: f32,
    /// A step down on the top's outer half (0 = flat top), for a two-level bezel.
    pub step: f32,
}

impl BezelSpec {
    /// A bezel `width` px wide around an opening of `r_in` px, proportioned like a machined
    /// motorsport ring (height 0.55 × width, chamfers 0.28 and 0.18 × width).
    #[must_use]
    pub fn ring(r_in: f32, width: f32) -> Self {
        Self {
            r_in,
            r_out: r_in + width,
            height: width * 0.55,
            drop: width * 0.4,
            chamfer_in: width * 0.28,
            chamfer_out: width * 0.18,
            fillet: (width * 0.04).max(0.6),
            step: 0.0,
        }
    }

    /// The lathe profile.
    #[must_use]
    pub fn profile(&self) -> Profile {
        let w = self.r_out - self.r_in;
        let ci = self.chamfer_in.clamp(0.0, w * 0.45);
        let co = self.chamfer_out.clamp(0.0, w * 0.3);
        let h = self.height.max(ci + 0.5);
        let f = self.fillet;
        let mut p = Profile::new()
            .sharp(self.r_in, -self.drop, 2)
            .round(self.r_in, h - ci, 0, f)
            .round(self.r_in + ci, h, 1, f);
        if self.step > 0.0 {
            let mid = self.r_in + ci + (w - ci - co) * 0.55;
            p = p.round(mid, h, 1, f).round(mid + self.step * 0.5, h - self.step, 1, f);
            p = p.round(self.r_out - co, h - self.step, 3, f);
            p = p.round(self.r_out, h - self.step - co, 2, f);
        } else {
            p = p.round(self.r_out - co, h, 3, f).round(self.r_out, h - co, 2, f);
        }
        p.sharp(self.r_out, -self.drop, 2).build()
    }
}

/// A sapphire or mineral crystal: flat or domed top, bevelled edge, flat underside (a closed
/// solid, so Cycles refracts through it). Slot 0 = the glass.
#[must_use]
pub fn crystal(r: f32, thickness: f32, dome: f32, edge_bevel: f32) -> Profile {
    let mut p = Profile::new();
    let n = 24;
    let top = |rr: f32| thickness + dome * (1.0 - (rr / r).powi(2)).max(0.0);
    let inner = (r - edge_bevel).max(r * 0.5);
    for k in 0..=n {
        let rr = inner * k as f32 / n as f32;
        p.points.push(ProfilePoint {
            r: rr,
            z: top(rr),
            mat: 0,
            sharp: false,
        });
    }
    p.points.push(ProfilePoint {
        r,
        z: (thickness - edge_bevel).max(thickness * 0.4),
        mat: 0,
        sharp: false,
    });
    p.points.push(ProfilePoint {
        r,
        z: 0.0,
        mat: 0,
        sharp: true,
    });
    p.points.push(ProfilePoint {
        r: 0.0,
        z: 0.0,
        mat: 0,
        sharp: true,
    });
    p
}

/// A flat dial face of radius `r` with a raised chapter ring step at `chapter` (0 = none).
/// Slot 0 = the face, slot 1 = the chapter ring.
#[must_use]
pub fn dial_face(r: f32, chapter: f32, chapter_h: f32) -> Profile {
    let mut p = Profile::new().sharp(0.0, 0.0, 0);
    if chapter > 0.0 && chapter < r {
        p = p
            .sharp(chapter, 0.0, 0)
            .round(chapter, chapter_h, 1, chapter_h * 0.3)
            .sharp(r, chapter_h, 1);
        p.sharp(r, -2.0, 1).build()
    } else {
        p.sharp(r, 0.0, 0).sharp(r, -2.0, 0).build()
    }
}

/// A domed hub cap or LED lens: radius `r`, total height `h`, a cylindrical collar `collar` px
/// tall under the dome. Slot 0 = dome, slot 1 = collar.
#[must_use]
pub fn dome(r: f32, h: f32, collar: f32) -> Profile {
    let mut p = Profile::new();
    let n = 20;
    let dh = (h - collar).max(0.5);
    for k in 0..=n {
        let a = (k as f32 / n as f32) * PI * 0.5;
        p.points.push(ProfilePoint {
            r: r * a.sin(),
            z: collar + dh * a.cos(),
            mat: 0,
            sharp: false,
        });
    }
    if collar > 0.0 {
        p.points.push(ProfilePoint {
            r,
            z: 0.0,
            mat: 1,
            sharp: true,
        });
    }
    p.points.push(ProfilePoint {
        r,
        z: -1.0,
        mat: 1,
        sharp: true,
    });
    p
}

/// A closed CCW outline in local px (x right, y down).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Outline {
    /// The vertices.
    pub points: Vec<[f32; 2]>,
}

impl Outline {
    /// `points` as a closed outline, turned to the library's winding (positive [`Outline::area`]).
    #[must_use]
    pub fn closed(points: Vec<[f32; 2]>) -> Self {
        let mut o = Self { points }.dedup();
        if o.area() < 0.0 {
            o.points.reverse();
        }
        o
    }

    /// A polygon whose corners are rounded with a radius of `r` px (less where a side is too short
    /// for that): a traced opening or pocket.
    #[must_use]
    pub fn rounded(corners: &[[f32; 2]], r: f32) -> Self {
        let n = corners.len();
        let mut points = Vec::new();
        for i in 0..n {
            let (a, b, c) = (corners[(i + n - 1) % n], corners[i], corners[(i + 1) % n]);
            let (la, lc) = ((a[0] - b[0]).hypot(a[1] - b[1]), (c[0] - b[0]).hypot(c[1] - b[1]));
            let to = |p: [f32; 2], l: f32| [(p[0] - b[0]) / l.max(1e-6), (p[1] - b[1]) / l.max(1e-6)];
            let (u, v) = (to(a, la), to(c, lc));
            // Half the angle between the two sides.
            let half = (u[0] * v[0] + u[1] * v[1]).clamp(-1.0, 1.0).acos() * 0.5;
            if r <= 0.0 || half < 1e-3 || half > PI * 0.5 - 1e-3 {
                points.push(b);
                continue;
            }
            let t = (r / half.tan()).min(0.5 * la.min(lc));
            let r = t * half.tan();
            let mid = [u[0] + v[0], u[1] + v[1]];
            let k = r / half.sin() / mid[0].hypot(mid[1]).max(1e-6);
            let o = [b[0] + mid[0] * k, b[1] + mid[1] * k];
            let (p, q) = ([b[0] + u[0] * t, b[1] + u[1] * t], [b[0] + v[0] * t, b[1] + v[1] * t]);
            let from = (p[1] - o[1]).atan2(p[0] - o[0]);
            let mut turn = (q[1] - o[1]).atan2(q[0] - o[0]) - from;
            if turn > PI {
                turn -= TAU;
            } else if turn < -PI {
                turn += TAU;
            }
            let steps = (turn.abs().to_degrees() / 6.0).ceil().max(2.0) as usize;
            for s in 0..=steps {
                let g = from + turn * s as f32 / steps as f32;
                points.push([o[0] + r * g.cos(), o[1] + r * g.sin()]);
            }
        }
        Self::closed(points)
    }

    /// The window between round neighbours, with corners of `fillet` px: what a mill opens in the arm between
    /// two dials. Each wall is a circle, its middle and its radius: the window lies outside it, or inside it
    /// where the radius is negative (a housing's arched border). `near` is a point in or by the window; it
    /// tells which of the places where two walls meet are meant. `None` where two walls do not meet, or leave no
    /// room for a corner.
    #[must_use]
    pub fn pocket(walls: &[([f32; 2], f32)], fillet: f32, near: [f32; 2]) -> Option<Self> {
        let far = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        let n = walls.len();
        // The middle of each corner: `fillet` px off two neighbouring walls.
        let mut middles = Vec::with_capacity(n);
        for i in 0..n {
            let ((p, rp), (q, rq)) = (walls[i], walls[(i + 1) % n]);
            let (a, b, d) = ((rp + fillet).abs(), (rq + fillet).abs(), far(p, q));
            let t = (d * d + a * a - b * b) / (2.0 * d.max(1e-6));
            if t.abs() > a {
                return None;
            }
            let s = (a * a - t * t).sqrt();
            let u = [(q[0] - p[0]) / d.max(1e-6), (q[1] - p[1]) / d.max(1e-6)];
            let at = |s: f32| [p[0] + t * u[0] - s * u[1], p[1] + t * u[1] + s * u[0]];
            let m = if far(at(s), near) < far(at(-s), near) {
                at(s)
            } else {
                at(-s)
            };
            // Room for the corner itself, and no other wall in it.
            if walls.iter().any(|&(c, r)| far(m, c) * r.signum() < r + fillet - 0.05) {
                return None;
            }
            middles.push(m);
        }
        let mut points = Vec::new();
        let mut arc = |c: [f32; 2], r: f32, from: [f32; 2], to: [f32; 2]| {
            let a = (from[1] - c[1]).atan2(from[0] - c[0]);
            let turn = ((to[1] - c[1]).atan2(to[0] - c[0]) - a + 3.0 * PI).rem_euclid(TAU) - PI;
            let steps = (turn.abs() * r / 3.0)
                .max(turn.abs().to_degrees() / 6.0)
                .ceil()
                .max(1.0) as usize;
            points.extend((0..steps).map(|k| {
                let (s, c1) = (a + turn * k as f32 / steps as f32).sin_cos();
                [c[0] + r * c1, c[1] + r * s]
            }));
        };
        let foot = |wall: usize, m: [f32; 2]| {
            let (c, r) = walls[wall];
            let d = far(m, c).max(1e-6);
            [0, 1].map(|k| c[k] + (m[k] - c[k]) / d * r.abs())
        };
        for i in 0..n {
            let next = (i + 1) % n;
            arc(
                walls[i].0,
                walls[i].1.abs(),
                foot(i, middles[(i + n - 1) % n]),
                foot(i, middles[i]),
            );
            arc(middles[i], fillet, foot(i, middles[i]), foot(next, middles[i]));
        }
        Some(Self::closed(points))
    }

    /// Px from `(x, y)` to the border: positive inside, negative outside.
    #[must_use]
    pub fn inner(&self, x: f32, y: f32) -> f32 {
        let n = self.points.len();
        let (mut best, mut inside) = (f32::MAX, false);
        for i in 0..n {
            let (a, b) = (self.points[i], self.points[(i + 1) % n]);
            let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
            let (wx, wy) = (x - a[0], y - a[1]);
            let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-9)).clamp(0.0, 1.0);
            let (dx, dy) = (wx - ex * t, wy - ey * t);
            best = best.min(dx * dx + dy * dy);
            if (a[1] > y) != (b[1] > y) && x < ex * (y - a[1]) / (b[1] - a[1]) + a[0] {
                inside = !inside;
            }
        }
        if inside {
            best.sqrt()
        } else {
            -best.sqrt()
        }
    }

    /// Px to the border as the whole outline makes itself felt at `(x, y)`: the distance to a lone
    /// straight side, and less near a corner or between two sides. Smooth on either side of the
    /// border, where the distance to the nearest side has a crease half way between two sides, which
    /// a polished face shows as a line. (The pull of a side falls off with the fourth power.)
    #[must_use]
    pub fn feel(&self, x: f32, y: f32) -> f32 {
        let mut pull = 0.0_f64;
        for (k, a) in self.points.iter().enumerate() {
            let b = self.points[(k + 1) % self.points.len()];
            let [ax, ay, bx, by] = [a[0] - x, a[1] - y, b[0] - x, b[1] - y].map(f64::from);
            let (dx, dy) = (bx - ax, by - ay);
            // Not hypot: that call alone made a cockpit plate take seconds.
            let len = (dx * dx + dy * dy).sqrt();
            if len < 1e-9 {
                continue;
            }
            let mid = (0.5 * (ax + bx)).powi(2) + (0.5 * (ay + by)).powi(2);
            if len * len < 0.01 * mid {
                pull += len / (mid * mid);
                continue;
            }
            // The integral of ds / (h^2 + s^2)^2 along the side, h px off its line.
            let (s0, s1) = ((ax * dx + ay * dy) / len, (bx * dx + by * dy) / len);
            let h = ((ax * dy - ay * dx) / len).abs();
            pull += if s0 * s1 > 0.0 && h < 0.02 * s0.abs().min(s1.abs()) {
                (s0.powi(-3) - s1.powi(-3)).abs() / 3.0
            } else {
                let h = h.max(1e-6);
                let part = |s: f64| s / (2.0 * h * h * (h * h + s * s)) + (s / h).atan() / (2.0 * h.powi(3));
                part(s1) - part(s0)
            };
        }
        (std::f64::consts::FRAC_PI_2 / pull.max(1e-30)).cbrt() as f32
    }

    /// A rounded rectangle centred on `(cx, cy)`.
    #[must_use]
    pub fn rrect(cx: f32, cy: f32, w: f32, h: f32, r: f32, segs: usize) -> Self {
        let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
        let (hx, hy) = (w * 0.5 - r, h * 0.5 - r);
        let mut points = Vec::new();
        for (sx, sy, a0) in [
            (1.0, 1.0, 0.0),
            (-1.0, 1.0, 90.0),
            (-1.0, -1.0, 180.0),
            (1.0, -1.0, 270.0_f32),
        ] {
            for i in 0..=segs {
                let a = (a0 + 90.0 * i as f32 / segs as f32).to_radians();
                points.push([cx + sx * hx + r * a.cos(), cy + sy * hy + r * a.sin()]);
            }
        }
        Self { points }.dedup()
    }

    /// A circle, with sides of about 4 px (they stand off the true circle by 0.01 px at a radius of 200).
    #[must_use]
    pub fn circle(at: [f32; 2], r: f32) -> Self {
        let n = ((r * PI * 0.5).ceil() as usize).clamp(48, 720);
        Self::closed(
            (0..n)
                .map(|k| {
                    let a = TAU * k as f32 / n as f32;
                    [at[0] + r * a.cos(), at[1] + r * a.sin()]
                })
                .collect(),
        )
    }

    /// Centre and radius when the outline is a circle.
    #[must_use]
    pub fn as_circle(&self) -> Option<([f32; 2], f32)> {
        let n = self.points.len() as f32;
        if self.points.len() < 24 {
            return None;
        }
        let sum = self.points.iter().fold([0.0, 0.0], |s, p| [s[0] + p[0], s[1] + p[1]]);
        let c = [sum[0] / n, sum[1] / n];
        let far = |p: &[f32; 2]| (p[0] - c[0]).hypot(p[1] - c[1]);
        let r = self.points.iter().map(far).sum::<f32>() / n;
        let round = self.points.iter().all(|p| (far(p) - r).abs() < 0.05 + 0.001 * r);
        round.then_some((c, r))
    }

    /// The same outline `by` px further on.
    #[must_use]
    pub fn moved(mut self, by: [f32; 2]) -> Self {
        for p in &mut self.points {
            *p = [p[0] + by[0], p[1] + by[1]];
        }
        self
    }

    /// The smooth union of circles `(cx, cy, r)`, filleted with blend width `k` px, sampled at
    /// `n` angles from `(ox, oy)` (the shape must be star-shaped from there).
    #[must_use]
    pub fn circle_union(circles: &[(f32, f32, f32)], k: f32, origin: (f32, f32), n: usize) -> Self {
        let sdf = |x: f32, y: f32| -> f32 {
            let mut d = f32::MAX;
            for &(cx, cy, r) in circles {
                let di = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() - r;
                d = if d == f32::MAX { di } else { smin(d, di, k) };
            }
            d
        };
        let reach = circles
            .iter()
            .map(|&(cx, cy, r)| ((cx - origin.0).powi(2) + (cy - origin.1).powi(2)).sqrt() + r + k)
            .fold(0.0_f32, f32::max)
            * 1.5;
        Self::traced([origin.0, origin.1], reach, n, sdf)
    }

    /// The outline of a shape given as a distance (`field`, 0 or less inside it), found at `n` angles
    /// from `origin` and at most `reach` px away. The shape must be star-shaped from there. Put a
    /// housing together from circles and boxes with [`smin`], and its fillets come by themselves.
    #[must_use]
    pub fn traced(origin: [f32; 2], reach: f32, n: usize, field: impl Fn(f32, f32) -> f32) -> Self {
        let mut points = Vec::with_capacity(n);
        for i in 0..n {
            let a = TAU * i as f32 / n as f32;
            let (dx, dy) = (a.cos(), a.sin());
            // March out from the origin to the last inside sample, then bisect the crossing.
            let steps = 400;
            let mut lo = 0.0;
            for s in 1..=steps {
                let t = reach * s as f32 / steps as f32;
                if field(origin[0] + dx * t, origin[1] + dy * t) <= 0.0 {
                    lo = t;
                }
            }
            let mut hi = lo + reach / steps as f32;
            let mut lo2 = lo;
            for _ in 0..30 {
                let mid = 0.5 * (lo2 + hi);
                if field(origin[0] + dx * mid, origin[1] + dy * mid) <= 0.0 {
                    lo2 = mid;
                } else {
                    hi = mid;
                }
            }
            points.push([origin[0] + dx * lo2, origin[1] + dy * lo2]);
        }
        Self { points }
    }

    /// Signed area in the y-down plane (positive = clockwise on screen = CCW in Blender's y-up).
    #[must_use]
    pub fn area(&self) -> f32 {
        let n = self.points.len();
        let mut s = 0.0;
        for i in 0..n {
            let [x0, y0] = self.points[i];
            let [x1, y1] = self.points[(i + 1) % n];
            s += x0 * y1 - x1 * y0;
        }
        s * 0.5
    }

    /// Bounding box `(x0, y0, x1, y1)`.
    #[must_use]
    pub fn bounds(&self) -> (f32, f32, f32, f32) {
        let mut b = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &[x, y] in &self.points {
            b.0 = b.0.min(x);
            b.1 = b.1.min(y);
            b.2 = b.2.max(x);
            b.3 = b.3.max(y);
        }
        b
    }

    fn dedup(mut self) -> Self {
        self.points
            .dedup_by(|a, b| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() < 1e-4);
        if self.points.len() > 2 {
            let (f, l) = (self.points[0], self.points[self.points.len() - 1]);
            if (f[0] - l[0]).abs() + (f[1] - l[1]).abs() < 1e-4 {
                self.points.pop();
            }
        }
        self
    }

    /// JSON for Blender: `[[x, y], ...]`.
    #[must_use]
    pub fn to_json(&self) -> Value {
        Value::Array(self.points.iter().map(|p| json!(p)).collect())
    }
}

/// Polynomial smooth minimum (blend width `k`).
#[must_use]
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// An explicit mesh in local px: vertices `[x, y, z]` and polygons (vertex indices, CCW seen
/// from +z), each polygon with a material slot.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    /// Vertices.
    pub verts: Vec<[f32; 3]>,
    /// Polygons.
    pub faces: Vec<Vec<u32>>,
    /// Material slot per polygon.
    pub mats: Vec<u8>,
    /// Shade smooth (false = flat facets).
    pub smooth: bool,
}

impl Mesh {
    /// Adds another mesh to this one.
    pub fn join(&mut self, other: Mesh) {
        let base = self.verts.len() as u32;
        self.verts.extend(other.verts);
        self.faces.extend(
            other
                .faces
                .into_iter()
                .map(|f| f.into_iter().map(|i| i + base).collect()),
        );
        self.mats.extend(other.mats);
    }

    /// Leans the body: what lies `d` px under the height `top` moves by `d * by`. A picture taken straight
    /// from above shows no sides; of a leaning body it does, as the film's numerals show theirs.
    #[must_use]
    pub fn leaning(mut self, top: f32, by: [f32; 2]) -> Self {
        for v in &mut self.verts {
            let d = (top - v[2]).max(0.0);
            (v[0], v[1]) = (v[0] + d * by[0], v[1] + d * by[1]);
        }
        self
    }

    /// JSON for Blender.
    #[must_use]
    pub fn to_json(&self) -> Value {
        json!({ "verts": self.verts, "faces": self.faces, "mats": self.mats, "smooth": self.smooth })
    }
}

/// How high a rounded edge of radius `r` stands `d` px in from its border (0 at the border, `r` from
/// `r` px on).
#[must_use]
pub fn round_over(d: f32, r: f32) -> f32 {
    let u = (r - d).clamp(0.0, r.max(0.0));
    (r * r - u * u).max(0.0).sqrt()
}

/// A grid point that lies on a border (within a thousandth of a cell) counts as on it. Rounding puts
/// it on either side otherwise, and the slivers of cells it leaves have no usable normal.
pub(super) fn on_border(d: f32, step: f32) -> f32 {
    if d.abs() < step * 1e-3 {
        0.0
    } else {
        d
    }
}

/// A sculpted body: the area of `bounds` (`x0, y0, x1, y1`) where `field` (px to the nearest border)
/// is positive, its top at `height(x, y, d)`. `slot(x, y, d)` picks the material and `wall` drops the
/// borders to a height, in a slot. Cells on a border are cut along it, so outlines are smooth and
/// openings are real holes. A crease inside the body follows the grid: cut edges come from
/// [`super::edge`], not from here (at 0.6 px a cell they came out beaded).
#[must_use]
pub fn cast(
    bounds: [f32; 4],
    step: f32,
    wall: Option<(f32, u8)>,
    field: impl Fn(f32, f32) -> f32,
    height: impl Fn(f32, f32, f32) -> f32,
    slot: impl Fn(f32, f32, f32) -> u8,
) -> Mesh {
    let [x0, y0, x1, y1] = bounds;
    let step = step.max(0.05);
    let (nx, ny) = (
        ((x1 - x0) / step).ceil().max(1.0) as usize,
        ((y1 - y0) / step).ceil().max(1.0) as usize,
    );
    let cells = (0..ny).flat_map(|j| (0..nx).map(move |i| (i, j)));
    cast_cells([x0, y0], step, cells, wall, field, height, slot)
}

/// [`cast`] over chosen cells of a grid only: columns and rows of `step` px from `origin`.
pub(super) fn cast_cells(
    origin: [f32; 2],
    step: f32,
    cells: impl IntoIterator<Item = (usize, usize)>,
    wall: Option<(f32, u8)>,
    field: impl Fn(f32, f32) -> f32,
    height: impl Fn(f32, f32, f32) -> f32,
    slot: impl Fn(f32, f32, f32) -> u8,
) -> Mesh {
    let [x0, y0] = origin;
    let at = |(i, j): (usize, usize)| [x0 + i as f32 * step, y0 + j as f32 * step];
    // How far inside each grid corner lies, worked out once.
    let mut known: HashMap<(usize, usize), f32> = HashMap::new();
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    // A vertex is a grid corner (a, a), or where the border crosses the grid line (a, b), a < b.
    let mut index: HashMap<[(usize, usize); 2], u32> = HashMap::new();
    // A wall has its own top vertices, so its shading never smears over the border.
    let mut walls: HashMap<u32, [u32; 2]> = HashMap::new();
    let mut add = |verts: &mut Vec<[f32; 3]>, key: [(usize, usize); 2], v: [f32; 3]| -> u32 {
        *index.entry(key).or_insert_with(|| {
            verts.push(v);
            (verts.len() - 1) as u32
        })
    };
    for (i, j) in cells {
        let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
        let d = c.map(|g| {
            *known.entry(g).or_insert_with(|| {
                let [x, y] = at(g);
                on_border(field(x, y), step)
            })
        });
        if d.iter().all(|&d| d <= 0.0) {
            continue;
        }
        let mut poly: Vec<(u32, bool)> = Vec::with_capacity(6);
        for k in 0..4 {
            let q = (k + 1) % 4;
            let (pp, pq, dp, dq) = (at(c[k]), at(c[q]), d[k], d[q]);
            if dp > 0.0 {
                let v = [pp[0], pp[1], height(pp[0], pp[1], dp)];
                poly.push((add(&mut mesh.verts, [c[k], c[k]], v), false));
            }
            if (dp > 0.0) != (dq > 0.0) {
                let t = (dp / (dp - dq)).clamp(0.0, 1.0);
                let (x, y) = (pp[0] + (pq[0] - pp[0]) * t, pp[1] + (pq[1] - pp[1]) * t);
                let v = [x, y, height(x, y, 0.0)];
                poly.push((add(&mut mesh.verts, [c[k].min(c[q]), c[k].max(c[q])], v), true));
            }
        }
        if poly.len() < 3 {
            continue;
        }
        for k in 0..poly.len() {
            let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
            if let (Some((floor, slot)), true, true) = (wall, a.1, b.1) {
                let mut down = |v: u32| {
                    *walls.entry(v).or_insert_with(|| {
                        let [x, y, z] = mesh.verts[v as usize];
                        let first = mesh.verts.len() as u32;
                        mesh.verts.extend([[x, y, z], [x, y, floor]]);
                        [first, first + 1]
                    })
                };
                let ([ta, wa], [tb, wb]) = (down(a.0), down(b.0));
                mesh.faces.push(vec![ta, tb, wb, wa]);
                mesh.mats.push(slot);
            }
        }
        let [mx, my] = [x0 + (i as f32 + 0.5) * step, y0 + (j as f32 + 0.5) * step];
        // Blender's y points up, so the order turns round.
        mesh.faces.push(poly.iter().rev().map(|v| v.0).collect());
        mesh.mats.push(slot(mx, my, field(mx, my).max(0.0)));
    }
    mesh
}

/// A faceted dauphine blade along the screen's −y axis, pivot at the origin. The blade runs from
/// `base` px to `tip` px from the pivot (both measured up the screen; negative values point
/// down, which is how counterweights are made). Two top facets meet in a ridge so one side
/// catches the key and the other falls dark: that is what makes a needle read as metal.
/// `half_w` = half width at the widest point, found at `widest` (0..1) of the way from base to
/// tip; `ridge` = ridge height; `lume_w` > 0 adds a raised lume strip from 45% to 90%.
/// Slot 0 = facets, slot 1 = lume, slot 2 = underside.
#[must_use]
pub fn blade(base: f32, tip: f32, half_w: f32, widest: f32, ridge: f32, lume_w: f32) -> Mesh {
    let at = |t: f32| -(base + (tip - base) * t);
    let yw = at(widest.clamp(0.05, 0.9));
    let ys = at(widest.clamp(0.05, 0.9) * 0.35);
    let verts = vec![
        [0.0, at(1.0), 0.0],       // 0 tip
        [-half_w, yw, 0.0],        // 1 left shoulder
        [0.0, yw, ridge],          // 2 ridge peak
        [half_w, yw, 0.0],         // 3 right shoulder
        [0.0, at(0.0), 0.0],       // 4 base point
        [-half_w * 0.75, ys, 0.0], // 5 left base shoulder
        [half_w * 0.75, ys, 0.0],  // 6 right base shoulder
        [0.0, ys, ridge * 0.8],    // 7 base ridge
    ];
    let mut faces: Vec<Vec<u32>> = vec![
        vec![0, 2, 1],
        vec![0, 3, 2],
        vec![1, 2, 7, 5],
        vec![2, 3, 6, 7],
        vec![5, 7, 4],
        vec![7, 6, 4],
    ];
    let mut mats = vec![0u8; faces.len()];
    faces.push(vec![0, 1, 5, 4, 6, 3]);
    mats.push(2);
    let mut mesh = Mesh {
        verts,
        faces,
        mats,
        smooth: false,
    };
    if lume_w > 0.0 {
        // Ridge height along the centre line between the peak (at `widest`) and the tip.
        let w = widest.clamp(0.05, 0.9);
        let z_at = |t: f32| {
            if t <= w {
                ridge
            } else {
                ridge * (1.0 - (t - w) / (1.0 - w))
            }
        };
        let b = mesh.verts.len() as u32;
        let lw = lume_w * 0.5;
        for &(t, sx) in &[(0.45_f32, -1.0_f32), (0.45, 1.0), (0.9, 1.0), (0.9, -1.0)] {
            mesh.verts.push([sx * lw * (1.15 - t * 0.5), at(t), z_at(t) + 0.6]);
        }
        mesh.faces.push(vec![b, b + 1, b + 2, b + 3]);
        mesh.mats.push(1);
    }
    mesh
}

/// Parameters for a parametric horological watch wheel or pinion (`#25 BugattiTourbillon` & `#34 PaganiHorologerie`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WatchWheelSpec {
    /// Number of teeth (`>= 6`).
    pub teeth: usize,
    /// Pitch circle radius (px).
    pub pitch_r: f32,
    /// Tooth height above the pitch circle (px).
    pub addendum: f32,
    /// Tooth depth below the pitch circle (px).
    pub dedendum: f32,
    /// Inner radius of the toothed rim (px). Ignored when `spokes == 0`.
    pub rim_inner_r: f32,
    /// Outer radius of the central hub (px).
    pub hub_r: f32,
    /// Central jewel/arbor bore radius (px, `0.0` for a solid centre).
    pub arbor_r: f32,
    /// Number of crossed spokes (`0` = solid pinion/wheel).
    pub spokes: usize,
    /// Width of each radial spoke (px).
    pub spoke_w: f32,
    /// Total wheel thickness (px).
    pub thick: f32,
    /// Anglage chamfer width/height on top rims and spokes (px).
    pub chamfer: f32,
}

impl WatchWheelSpec {
    /// Standard involute wheel proportions (`module = 2 * pitch_r / teeth`) with `spokes` crossed arms.
    #[must_use]
    pub fn wheel(teeth: usize, pitch_r: f32, spokes: usize) -> Self {
        let teeth = teeth.max(6);
        let m = (2.0 * pitch_r / teeth as f32).max(0.5);
        let r_root = (pitch_r - 1.25 * m).max(4.0);
        Self {
            teeth,
            pitch_r,
            addendum: m,
            dedendum: 1.25 * m,
            rim_inner_r: (r_root * 0.80).max(3.0),
            hub_r: (r_root * 0.28).max(2.0),
            arbor_r: (r_root * 0.12).max(0.8),
            spokes,
            spoke_w: (r_root * 0.08).max(1.5),
            thick: (m * 1.4).max(2.0),
            chamfer: (m * 0.25).clamp(0.3, 1.2),
        }
    }

    /// Solid pinion (`spokes = 0`) with `teeth` leaves at `pitch_r`.
    #[must_use]
    pub fn pinion(teeth: usize, pitch_r: f32) -> Self {
        let mut s = Self::wheel(teeth, pitch_r, 0);
        s.hub_r = 0.0;
        s.rim_inner_r = 0.0;
        s
    }
}

/// Builds a parametric involute watch wheel or pinion mesh with anglage chamfers and optional
/// crossed spokes (`WatchWheelSpec`).
///
/// Material slots: `0` = flat/brushed wheel face, `1` = polished anglage chamfers & tooth flanks,
/// `2` = underside & bore walls.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn watch_wheel(spec: &WatchWheelSpec) -> Mesh {
    let teeth = spec.teeth.max(6);
    let r_pitch = spec.pitch_r.max(3.0);
    let r_tip = r_pitch + spec.addendum.max(0.2);
    let r_root = (r_pitch - spec.dedendum.max(0.2)).max(1.5);
    let thick = spec.thick.max(0.5);
    let ch = spec.chamfer.clamp(0.0, thick * 0.45);
    let z_ch = thick - ch;

    let mut mesh = Mesh {
        smooth: false,
        ..Mesh::default()
    };

    // Build 6 perimeter samples per tooth (50% tooth width at pitch circle).
    let n_per = teeth * 6;
    let mut perim: Vec<[f32; 2]> = Vec::with_capacity(n_per);
    let dp = TAU / teeth as f32;
    let pattern = [
        (0.00_f32, r_root),
        (0.15, r_root),
        (0.25, r_pitch),
        (0.36, r_tip),
        (0.64, r_tip),
        (0.75, r_pitch),
    ];
    for t in 0..teeth {
        let base_a = t as f32 * dp;
        for &(frac, r) in &pattern {
            let a = base_a + frac * dp;
            perim.push([r * a.cos(), r * a.sin()]);
        }
    }

    let push_ring_pair = |mesh: &mut Mesh, pts: &[[f32; 2]], z_bot: f32, z_top: f32| -> (u32, u32) {
        let b = mesh.verts.len() as u32;
        for &[x, y] in pts {
            mesh.verts.push([x, y, z_bot]);
        }
        let t = mesh.verts.len() as u32;
        for &[x, y] in pts {
            mesh.verts.push([x, y, z_top]);
        }
        (b, t)
    };

    let spoked = spec.spokes > 0 && spec.rim_inner_r > spec.hub_r + 1.0 && spec.rim_inner_r < r_root - 1.0;
    let r_inner = if spoked {
        spec.rim_inner_r
    } else {
        spec.arbor_r.clamp(0.0, r_root - 0.5)
    };

    // Outer perimeter (bottom z=0, chamfer shoulder z=z_ch, top inset by chamfer if r_inner permits).
    let (ob, oc) = push_ring_pair(&mut mesh, &perim, 0.0, z_ch);
    let top_perim: Vec<[f32; 2]> = perim
        .iter()
        .map(|&[x, y]| {
            let r = x.hypot(y).max(1e-4);
            let nr = (r - ch * 0.7).max(r_inner + 0.1);
            let s = nr / r;
            [x * s, y * s]
        })
        .collect();
    let ot = mesh.verts.len() as u32;
    for &[x, y] in &top_perim {
        mesh.verts.push([x, y, thick]);
    }

    // Outer tooth walls (0 -> z_ch) and outer anglage bevel (z_ch -> thick), slot 1.
    for i in 0..n_per {
        let j = (i + 1) % n_per;
        let ii = i as u32;
        let jj = j as u32;
        mesh.faces.push(vec![ob + ii, ob + jj, oc + jj, oc + ii]);
        mesh.mats.push(1);
        if ch > 0.0 {
            mesh.faces.push(vec![oc + ii, oc + jj, ot + jj, ot + ii]);
            mesh.mats.push(1);
        }
    }

    // Inner ring (rim inner wall for spoked wheel, or arbor bore for solid wheel/pinion).
    let inner_pts: Vec<[f32; 2]> = (0..n_per)
        .map(|i| {
            let a = TAU * i as f32 / n_per as f32;
            [r_inner * a.cos(), r_inner * a.sin()]
        })
        .collect();
    if r_inner > 0.0 {
        let (ib, ic) = push_ring_pair(&mut mesh, &inner_pts, 0.0, z_ch);
        let top_inner: Vec<[f32; 2]> = inner_pts
            .iter()
            .map(|&[x, y]| {
                let r = x.hypot(y).max(1e-4);
                let nr = r + ch * 0.7;
                let s = nr / r;
                [x * s, y * s]
            })
            .collect();
        let it = mesh.verts.len() as u32;
        for &[x, y] in &top_inner {
            mesh.verts.push([x, y, thick]);
        }
        for i in 0..n_per {
            let j = (i + 1) % n_per;
            let ii = i as u32;
            let jj = j as u32;
            // Inner wall (faces inward), slot 2 (or 1 for anglage).
            mesh.faces.push(vec![ib + jj, ib + ii, ic + ii, ic + jj]);
            mesh.mats.push(2);
            if ch > 0.0 {
                mesh.faces.push(vec![ic + jj, ic + ii, it + ii, it + jj]);
                mesh.mats.push(1);
            }
            // Top face (slot 0) and bottom face (slot 2).
            mesh.faces.push(vec![it + ii, it + jj, ot + jj, ot + ii]);
            mesh.mats.push(0);
            mesh.faces.push(vec![ib + jj, ib + ii, ob + ii, ob + jj]);
            mesh.mats.push(2);
        }
    } else {
        let c_top = mesh.verts.len() as u32;
        mesh.verts.push([0.0, 0.0, thick]);
        let c_bot = mesh.verts.len() as u32;
        mesh.verts.push([0.0, 0.0, 0.0]);
        for i in 0..n_per {
            let j = (i + 1) % n_per;
            let ii = i as u32;
            let jj = j as u32;
            mesh.faces.push(vec![c_top, ot + ii, ot + jj]);
            mesh.mats.push(0);
            mesh.faces.push(vec![c_bot, ob + jj, ob + ii]);
            mesh.mats.push(2);
        }
    }

    // If spoked, add central hub annulus + crossed spokes with anglage chamfers.
    if spoked {
        let n_hub = (spec.spokes * 6).max(24);
        let hub_r = spec.hub_r;
        let arbor_r = spec.arbor_r.clamp(0.0, hub_r - 0.4);
        let hub_out: Vec<[f32; 2]> = (0..n_hub)
            .map(|i| {
                let a = TAU * i as f32 / n_hub as f32;
                [hub_r * a.cos(), hub_r * a.sin()]
            })
            .collect();
        let (hb, ht) = push_ring_pair(&mut mesh, &hub_out, 0.0, thick);
        for i in 0..n_hub {
            let j = (i + 1) % n_hub;
            mesh.faces
                .push(vec![hb + i as u32, hb + j as u32, ht + j as u32, ht + i as u32]);
            mesh.mats.push(1);
        }
        if arbor_r > 0.0 {
            let arb: Vec<[f32; 2]> = (0..n_hub)
                .map(|i| {
                    let a = TAU * i as f32 / n_hub as f32;
                    [arbor_r * a.cos(), arbor_r * a.sin()]
                })
                .collect();
            let (ab, at) = push_ring_pair(&mut mesh, &arb, 0.0, thick);
            for i in 0..n_hub {
                let j = (i + 1) % n_hub;
                let ii = i as u32;
                let jj = j as u32;
                mesh.faces.push(vec![ab + jj, ab + ii, at + ii, at + jj]);
                mesh.mats.push(2);
                mesh.faces.push(vec![at + ii, at + jj, ht + jj, ht + ii]);
                mesh.mats.push(0);
                mesh.faces.push(vec![ab + jj, ab + ii, hb + ii, hb + jj]);
                mesh.mats.push(2);
            }
        } else {
            let c_top = mesh.verts.len() as u32;
            mesh.verts.push([0.0, 0.0, thick]);
            let c_bot = mesh.verts.len() as u32;
            mesh.verts.push([0.0, 0.0, 0.0]);
            for i in 0..n_hub {
                let j = (i + 1) % n_hub;
                mesh.faces.push(vec![c_top, ht + i as u32, ht + j as u32]);
                mesh.mats.push(0);
                mesh.faces.push(vec![c_bot, hb + j as u32, hb + i as u32]);
                mesh.mats.push(2);
            }
        }

        // Crossed radial spokes with chamfered top edges.
        let r0 = (hub_r - 0.4).max(arbor_r + 0.2);
        let r1 = r_inner + 0.4;
        let hw = (spec.spoke_w * 0.5).max(0.5);
        let hw_top = (hw - ch * 0.7).max(0.2);
        for s in 0..spec.spokes {
            let a = TAU * s as f32 / spec.spokes as f32;
            let (sa, ca) = a.sin_cos();
            let pt = |rad: f32, w: f32, z: f32| [rad * ca - w * sa, rad * sa + w * ca, z];
            let base = mesh.verts.len() as u32;
            mesh.verts.extend([
                pt(r0, -hw, 0.0),       // 0
                pt(r1, -hw, 0.0),       // 1
                pt(r1, hw, 0.0),        // 2
                pt(r0, hw, 0.0),        // 3
                pt(r0, -hw, z_ch),      // 4
                pt(r1, -hw, z_ch),      // 5
                pt(r1, hw, z_ch),       // 6
                pt(r0, hw, z_ch),       // 7
                pt(r0, -hw_top, thick), // 8
                pt(r1, -hw_top, thick), // 9
                pt(r1, hw_top, thick),  // 10
                pt(r0, hw_top, thick),  // 11
            ]);
            mesh.faces.extend([
                vec![base + 8, base + 9, base + 10, base + 11], // top flat (0)
                vec![base + 4, base + 5, base + 9, base + 8],   // left chamfer (1)
                vec![base + 6, base + 7, base + 11, base + 10], // right chamfer (1)
                vec![base, base + 1, base + 5, base + 4],       // left wall (1)
                vec![base + 2, base + 3, base + 7, base + 6],   // right wall (1)
                vec![base + 3, base + 2, base + 1, base],       // underside (2)
            ]);
            mesh.mats.extend([0, 1, 1, 1, 1, 2]);
        }
    }

    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pocket_keeps_its_distance_from_the_walls_round_it() {
        // Between two dials 365 px apart, inside a housing's arch over both.
        let walls = [([0.0, 0.0], 220.0), ([365.0, 0.0], 150.0), ([140.0, 640.0], -840.0)];
        let far = |p: [f32; 2], c: [f32; 2]| (p[0] - c[0]).hypot(p[1] - c[1]);
        let o = Outline::pocket(&walls, 10.0, [240.0, -130.0]).unwrap();
        assert!(o.area() > 3000.0, "{}", o.area());
        for (c, r) in walls {
            let off: Vec<f32> = o.points.iter().map(|p| (far(*p, c) - r.abs()) * r.signum()).collect();
            let nearest = off.iter().copied().fold(f32::MAX, f32::min);
            assert!(nearest.abs() < 0.05, "it follows the wall at {c:?}: {nearest}");
            let along = off.iter().filter(|d| d.abs() < 0.05).count();
            assert!(along > 8, "a side of it lies on the wall at {c:?}: {along}");
        }
        // The corners are round: no two sides turn by more than one step of a fillet.
        let n = o.points.len();
        let side = |i: usize| {
            let (a, b) = (o.points[i % n], o.points[(i + 1) % n]);
            (b[1] - a[1]).atan2(b[0] - a[0])
        };
        let turn = |i: usize| (side(i + 1) - side(i) + 3.0 * PI).rem_euclid(TAU) - PI;
        assert!((0..n).all(|i| turn(i).abs() < 0.13), "a crisp corner");
        // A corner that does not fit, or a wall the others do not reach, leaves none.
        assert!(Outline::pocket(&walls, 60.0, [240.0, -130.0]).is_none());
        let wide = [walls[0], walls[1], (walls[2].0, -900.0)];
        assert!(Outline::pocket(&wide, 10.0, [240.0, -130.0]).is_none());
    }

    #[test]
    fn bezel_profile_spans_the_ring_and_rises_to_its_height() {
        let b = BezelSpec::ring(226.0, 18.0);
        let p = b.profile();
        let (r0, r1, z0, z1) = p.extents();
        assert!((r0 - 226.0).abs() < 1e-3, "r_min {r0}");
        assert!((r1 - 244.0).abs() < 1e-3, "r_max {r1}");
        assert!(z0 < 0.0 && (z1 - b.height).abs() < 0.2, "z {z0}..{z1}");
        // Fillets add smooth arc points; the first and last stay sharp.
        assert!(p.points.len() > 12);
        assert!(p.points[0].sharp && p.points[p.points.len() - 1].sharp);
        assert!(p.points.iter().any(|q| !q.sharp));
        // Every point is inside the ring.
        assert!(p.points.iter().all(|q| q.r >= 226.0 - 1e-3 && q.r <= 244.0 + 1e-3));
    }

    #[test]
    fn fillet_keeps_points_on_both_tangents() {
        let pts = [
            ProfilePoint {
                r: 0.0,
                z: 0.0,
                mat: 0,
                sharp: true,
            },
            ProfilePoint {
                r: 10.0,
                z: 0.0,
                mat: 0,
                sharp: true,
            },
            ProfilePoint {
                r: 10.0,
                z: 10.0,
                mat: 0,
                sharp: true,
            },
        ];
        let out = fillet(&pts, &[0.0, 2.0, 0.0], 6);
        // The corner (10, 0) is gone; the arc starts at (8, 0) and ends at (10, 2).
        assert!(out.iter().all(|p| !((p.r - 10.0).abs() < 1e-3 && p.z.abs() < 1e-3)));
        assert!(out.iter().any(|p| (p.r - 8.0).abs() < 1e-3 && p.z.abs() < 1e-3));
        assert!(out
            .iter()
            .any(|p| (p.r - 10.0).abs() < 1e-3 && (p.z - 2.0).abs() < 1e-3));
        // Every arc point is 2 px from the centre (8, 2).
        for p in &out[1..out.len() - 1] {
            let d = ((p.r - 8.0).powi(2) + (p.z - 2.0).powi(2)).sqrt();
            assert!((d - 2.0).abs() < 1e-3, "arc radius {d}");
        }
    }

    #[test]
    fn crystal_and_dome_close_on_the_axis() {
        let c = crystal(96.0, 6.0, 4.0, 1.5);
        assert_eq!(c.points[0].r, 0.0);
        assert_eq!(c.points[c.points.len() - 1].r, 0.0);
        assert!((c.points[0].z - 10.0).abs() < 1e-4);
        let d = dome(12.0, 8.0, 2.0);
        assert!(d.points[0].r.abs() < 1e-4 && (d.points[0].z - 8.0).abs() < 1e-4);
    }

    #[test]
    fn circle_union_covers_every_circle_and_fills_the_waist() {
        let circles = [(-416.0, 24.0, 196.0), (0.0, -14.0, 260.0), (416.0, 24.0, 196.0)];
        let o = Outline::circle_union(&circles, 60.0, (0.0, 0.0), 720);
        let (x0, y0, x1, y1) = o.bounds();
        assert!(x0 <= -611.0 && x1 >= 611.0, "x {x0}..{x1}");
        assert!(y0 <= -273.0 && y1 >= 219.0, "y {y0}..{y1}");
        // The fillet pushes the waist between two circles beyond the bare circles.
        let waist = o
            .points
            .iter()
            .filter(|p| (p[0] - 230.0).abs() < 6.0 && p[1] < 0.0)
            .map(|p| p[1])
            .fold(f32::MAX, f32::min);
        let bare = -14.0 - (260.0_f32.powi(2) - 230.0_f32.powi(2)).sqrt();
        assert!(waist < bare, "waist {waist} vs bare {bare}");
        assert!(o.area().abs() > 300_000.0);
    }

    #[test]
    fn rrect_is_closed_without_duplicates() {
        let o = Outline::rrect(0.0, 0.0, 100.0, 40.0, 10.0, 8);
        let (x0, y0, x1, y1) = o.bounds();
        assert!((x0 + 50.0).abs() < 1e-3 && (x1 - 50.0).abs() < 1e-3);
        assert!((y0 + 20.0).abs() < 1e-3 && (y1 - 20.0).abs() < 1e-3);
        let f = o.points[0];
        let l = o.points[o.points.len() - 1];
        assert!((f[0] - l[0]).abs() + (f[1] - l[1]).abs() > 1e-3);
    }

    #[test]
    fn a_rounded_polygon_has_real_arcs_in_either_winding() {
        let square = [[0.0, 0.0], [100.0, 0.0], [100.0, 60.0], [0.0, 60.0]];
        let back: Vec<[f32; 2]> = square.iter().rev().copied().collect();
        for corners in [&square[..], &back[..]] {
            let o = Outline::rounded(corners, 12.0);
            assert!(o.area() > 0.0);
            // What four corners of radius 12 leave of the rectangle: (4 - pi) r^2 less.
            assert!((o.area() - (6000.0 - (4.0 - PI) * 144.0)).abs() < 1.5, "{}", o.area());
            // The distance to the border, inside, outside and off a corner.
            assert!((o.inner(50.0, 30.0) - 30.0).abs() < 1e-3);
            assert!((o.inner(50.0, -8.0) + 8.0).abs() < 1e-3);
            let off = 12.0 - 12.0 * 2.0_f32.sqrt();
            assert!((o.inner(0.0, 0.0) - off).abs() < 0.03, "{}", o.inner(0.0, 0.0));
        }
    }

    #[test]
    fn a_cast_body_has_true_borders_and_walls() {
        let ring = |x: f32, y: f32| (40.0 - x.hypot(y)).min(x.hypot(y) - 20.0);
        let m = cast(
            [-42.0, -42.0, 42.0, 42.0],
            1.0,
            Some((-5.0, 2)),
            ring,
            |_, _, d| 3.0 + round_over(d, 4.0),
            |_, _, d| u8::from(d < 1.6),
        );
        assert!(m.faces.iter().flatten().all(|&i| (i as usize) < m.verts.len()));
        assert_eq!(m.faces.len(), m.mats.len());
        let top = m.verts.iter().map(|v| v[2]).fold(f32::MIN, f32::max);
        assert!((top - 7.0).abs() < 1e-3);
        // The walls stand on the two circles, not on grid lines.
        for v in m.verts.iter().filter(|v| v[2] == -5.0) {
            let r = v[0].hypot(v[1]);
            assert!((r - 40.0).abs() < 0.01 || (r - 20.0).abs() < 0.01, "{r}");
        }
        let area: f32 = m
            .faces
            .iter()
            .zip(&m.mats)
            .filter(|(_, s)| **s != 2)
            .map(|(f, _)| {
                let o = f.iter().map(|&i| m.verts[i as usize]).map(|v| [v[0], v[1]]).collect();
                -Outline { points: o }.area()
            })
            .sum();
        assert!((area - PI * 1200.0).abs() < 12.0, "{area}");
        // Without a wall there is only the top.
        let flat = cast([-42.0, -42.0, 42.0, 42.0], 1.0, None, ring, |_, _, _| 1.0, |_, _, _| 0);
        assert!(flat.verts.iter().all(|v| v[2] == 1.0));
    }

    #[test]
    fn blade_points_up_with_a_raised_ridge() {
        let m = blade(104.0, 208.0, 9.0, 0.25, 4.0, 6.0);
        let min_y = m.verts.iter().map(|v| v[1]).fold(f32::MAX, f32::min);
        let max_z = m.verts.iter().map(|v| v[2]).fold(f32::MIN, f32::max);
        assert!((min_y + 208.0).abs() < 1e-3);
        assert!((max_z - 4.0).abs() < 1e-3);
        assert_eq!(m.mats.iter().filter(|&&s| s == 1).count(), 1, "one lume insert");
        assert_eq!(m.faces.len(), m.mats.len());
        assert!(m.faces.iter().flatten().all(|&i| (i as usize) < m.verts.len()));
    }

    #[test]
    fn watch_wheel_and_pinion_have_valid_teeth_spokes_and_bores() {
        let spec = WatchWheelSpec::wheel(48, 80.0, 5);
        let w = watch_wheel(&spec);
        assert!(!w.verts.is_empty());
        assert_eq!(w.faces.len(), w.mats.len());
        assert!(w.faces.iter().flatten().all(|&i| (i as usize) < w.verts.len()));
        assert!(w.mats.contains(&0) && w.mats.contains(&1) && w.mats.contains(&2));
        let max_r = w.verts.iter().map(|v| v[0].hypot(v[1])).fold(0.0_f32, f32::max);
        assert!(
            (max_r - (spec.pitch_r + spec.addendum)).abs() < 1e-3,
            "tip radius {max_r}"
        );

        let p_spec = WatchWheelSpec::pinion(12, 18.0);
        let p = watch_wheel(&p_spec);
        assert!(!p.verts.is_empty());
        assert_eq!(p.faces.len(), p.mats.len());
        assert!(p.faces.iter().flatten().all(|&i| (i as usize) < p.verts.len()));
        assert!(w.faces.len() > p.faces.len());
    }
}
