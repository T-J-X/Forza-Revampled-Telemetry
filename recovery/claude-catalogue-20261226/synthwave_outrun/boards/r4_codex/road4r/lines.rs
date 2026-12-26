#![allow(dead_code,unused_imports)]
mod kit{
use std::f32::consts::PI;
use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

/// Degrees to radians.
#[inline]
#[must_use]
pub fn deg(degrees: f32) -> f32 {
    degrees * (PI / 180.0)
}

/// `value` with NaN and infinities replaced by `fallback`. Each replacement counts as a repair
/// (see [`repairs`]).
#[inline]
#[must_use]
pub fn finite_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value
    } else {
        note_repair();
        fallback
    }
}

thread_local! {
    static REPAIRS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Counts one repair on this thread: a NaN or infinity the kit replaced ([`finite_or`]), or a
/// non-finite transform or shape it ignored.
#[cold]
pub(crate) fn note_repair() {
    REPAIRS.with(|r| r.set(r.get().wrapping_add(1)));
}

/// Repairs made on this thread so far. A healthy cluster makes none: a repair means the cluster
/// computed a NaN or an infinity that the kit hid (a needle left where it was, a shape dropped).
/// The robustness gate (G5 in `fh6-clusters/tests/dash_gates.rs`) checks that this does not move
/// while it drives each dash with hostile telemetry.
#[must_use]
pub fn repairs() -> u64 {
    REPAIRS.with(std::cell::Cell::get)
}

/// Linear interpolation `a + (b - a) * t`.
#[inline]
#[must_use]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Hermite smoothstep of `x` between `e0` and `e1`.
#[inline]
#[must_use]
pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A 2D vector or point.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    /// X component.
    pub x: f32,
    /// Y component (down on screen).
    pub y: f32,
}

/// Shorthand for [`Vec2::new`].
#[inline]
#[must_use]
pub const fn vec2(x: f32, y: f32) -> Vec2 {
    Vec2 { x, y }
}

impl Vec2 {
    /// The origin.
    pub const ZERO: Vec2 = vec2(0.0, 0.0);
    /// (1, 1).
    pub const ONE: Vec2 = vec2(1.0, 1.0);

    /// A vector from components.
    #[inline]
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// Both components equal to `v`.
    #[inline]
    #[must_use]
    pub const fn splat(v: f32) -> Self {
        Self { x: v, y: v }
    }

    /// The unit vector at `angle` (clockwise from 3 o'clock on screen).
    #[inline]
    #[must_use]
    pub fn from_angle(angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        Self { x: c, y: s }
    }

    /// `center + from_angle(angle) * radius`.
    #[inline]
    #[must_use]
    pub fn polar(center: Vec2, radius: f32, angle: f32) -> Self {
        center + Self::from_angle(angle) * radius
    }

    /// Dot product.
    #[inline]
    #[must_use]
    pub fn dot(self, o: Vec2) -> f32 {
        self.x * o.x + self.y * o.y
    }

    /// 2D cross product (z of the 3D cross).
    #[inline]
    #[must_use]
    pub fn cross(self, o: Vec2) -> f32 {
        self.x * o.y - self.y * o.x
    }

    /// Euclidean length.
    #[inline]
    #[must_use]
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// Unit vector in the same direction, or zero for a zero vector.
    #[inline]
    #[must_use]
    pub fn normalize_or_zero(self) -> Self {
        let l = self.length();
        if l > 1e-12 {
            self * (1.0 / l)
        } else {
            Self::ZERO
        }
    }

    /// Rotated by 90 degrees clockwise on screen: (x, y) -> (-y, x).
    #[inline]
    #[must_use]
    pub fn perp(self) -> Self {
        Self { x: -self.y, y: self.x }
    }

    /// Rotated by `angle`.
    #[inline]
    #[must_use]
    pub fn rotate(self, angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        Self {
            x: self.x * c - self.y * s,
            y: self.x * s + self.y * c,
        }
    }

    /// Angle of the vector (clockwise from 3 o'clock).
    #[inline]
    #[must_use]
    pub fn angle(self) -> f32 {
        self.y.atan2(self.x)
    }

    /// Component-wise minimum.
    #[inline]
    #[must_use]
    pub fn min(self, o: Vec2) -> Self {
        Self {
            x: self.x.min(o.x),
            y: self.y.min(o.y),
        }
    }

    /// Component-wise maximum.
    #[inline]
    #[must_use]
    pub fn max(self, o: Vec2) -> Self {
        Self {
            x: self.x.max(o.x),
            y: self.y.max(o.y),
        }
    }

    /// Linear interpolation towards `o`.
    #[inline]
    #[must_use]
    pub fn lerp(self, o: Vec2, t: f32) -> Self {
        self + (o - self) * t
    }

    /// Component-wise product.
    #[inline]
    #[must_use]
    pub fn mul_elem(self, o: Vec2) -> Self {
        Self {
            x: self.x * o.x,
            y: self.y * o.y,
        }
    }

    /// True when both components are finite.
    #[inline]
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }

    /// Non-finite components replaced by 0.
    #[inline]
    #[must_use]
    pub fn sanitized(self) -> Self {
        Self {
            x: finite_or(self.x, 0.0),
            y: finite_or(self.y, 0.0),
        }
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    #[inline]
    fn add(self, o: Vec2) -> Vec2 {
        vec2(self.x + o.x, self.y + o.y)
    }
}
impl AddAssign for Vec2 {
    #[inline]
    fn add_assign(&mut self, o: Vec2) {
        self.x += o.x;
        self.y += o.y;
    }
}
impl Sub for Vec2 {
    type Output = Vec2;
    #[inline]
    fn sub(self, o: Vec2) -> Vec2 {
        vec2(self.x - o.x, self.y - o.y)
    }
}
impl SubAssign for Vec2 {
    #[inline]
    fn sub_assign(&mut self, o: Vec2) {
        self.x -= o.x;
        self.y -= o.y;
    }
}
impl Mul<f32> for Vec2 {
    type Output = Vec2;
    #[inline]
    fn mul(self, s: f32) -> Vec2 {
        vec2(self.x * s, self.y * s)
    }
}
impl Neg for Vec2 {
    type Output = Vec2;
    #[inline]
    fn neg(self) -> Vec2 {
        vec2(-self.x, -self.y)
    }
}
impl From<[f32; 2]> for Vec2 {
    #[inline]
    fn from(v: [f32; 2]) -> Self {
        vec2(v[0], v[1])
    }
}
impl From<(f32, f32)> for Vec2 {
    #[inline]
    fn from(v: (f32, f32)) -> Self {
        vec2(v.0, v.1)
    }
}

/// An axis-aligned rectangle given by its minimum and maximum corners.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    /// Top-left corner.
    pub min: Vec2,
    /// Bottom-right corner.
    pub max: Vec2,
}

impl Rect {
    /// A rectangle from its corners (any order).
    #[inline]
    #[must_use]
    pub fn from_points(a: Vec2, b: Vec2) -> Self {
        Self {
            min: a.min(b),
            max: a.max(b),
        }
    }

    /// A rectangle from x, y, width and height.
    #[inline]
    #[must_use]
    pub fn from_xywh(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self::from_points(vec2(x, y), vec2(x + w, y + h))
    }

    /// A rectangle centred on `center` with the given full size.
    #[inline]
    #[must_use]
    pub fn from_center_size(center: Vec2, size: Vec2) -> Self {
        let h = size * 0.5;
        Self::from_points(center - h, center + h)
    }

    /// An empty rectangle that any union replaces.
    pub const EMPTY: Rect = Rect {
        min: vec2(f32::MAX, f32::MAX),
        max: vec2(f32::MIN, f32::MIN),
    };

    /// Width.
    #[inline]
    #[must_use]
    pub fn width(&self) -> f32 {
        self.max.x - self.min.x
    }

    /// Height.
    #[inline]
    #[must_use]
    pub fn height(&self) -> f32 {
        self.max.y - self.min.y
    }

    /// Size as a vector.
    #[inline]
    #[must_use]
    pub fn size(&self) -> Vec2 {
        self.max - self.min
    }

    /// Centre point.
    #[inline]
    #[must_use]
    pub fn center(&self) -> Vec2 {
        (self.min + self.max) * 0.5
    }

    /// True when the rectangle has no area.
    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        !(self.max.x > self.min.x && self.max.y > self.min.y)
    }

    /// Grown by `d` on every side (negative shrinks).
    #[inline]
    #[must_use]
    pub fn expand(&self, d: f32) -> Self {
        Self {
            min: self.min - Vec2::splat(d),
            max: self.max + Vec2::splat(d),
        }
    }

    /// Shrunk by `d` on every side.
    #[inline]
    #[must_use]
    pub fn inset(&self, d: f32) -> Self {
        self.expand(-d)
    }

    /// The smallest rectangle containing both.
    #[inline]
    #[must_use]
    pub fn union(&self, o: &Rect) -> Self {
        Self {
            min: self.min.min(o.min),
            max: self.max.max(o.max),
        }
    }

    /// The overlap of both (possibly empty).
    #[inline]
    #[must_use]
    pub fn intersect(&self, o: &Rect) -> Self {
        Self {
            min: self.min.max(o.min),
            max: self.max.min(o.max),
        }
    }

    /// True when `p` lies inside (edges included).
    #[inline]
    #[must_use]
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y
    }

    /// A point at normalised coordinates (0,0 = top-left, 1,1 = bottom-right).
    #[inline]
    #[must_use]
    pub fn at(&self, u: f32, v: f32) -> Vec2 {
        vec2(lerp(self.min.x, self.max.x, u), lerp(self.min.y, self.max.y, v))
    }

    /// Moved by `d`.
    #[inline]
    #[must_use]
    pub fn translate(&self, d: Vec2) -> Self {
        Self {
            min: self.min + d,
            max: self.max + d,
        }
    }

    /// `[min.x, min.y, max.x, max.y]`.
    #[inline]
    #[must_use]
    pub fn to_array(&self) -> [f32; 4] {
        [self.min.x, self.min.y, self.max.x, self.max.y]
    }
}

/// A 2D affine transform: `p' = (a*x + c*y + tx, b*x + d*y + ty)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine {
    /// `[a, b, c, d, tx, ty]`.
    pub m: [f32; 6],
}

impl Default for Affine {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Affine {
    /// The identity transform.
    pub const IDENTITY: Affine = Affine {
        m: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
    };

    /// A translation.
    #[inline]
    #[must_use]
    pub fn translate(t: Vec2) -> Self {
        Self {
            m: [1.0, 0.0, 0.0, 1.0, t.x, t.y],
        }
    }

    /// A uniform scale about the origin.
    #[inline]
    #[must_use]
    pub fn scale(s: f32) -> Self {
        Self::scale_xy(s, s)
    }

    /// A non-uniform scale about the origin.
    #[inline]
    #[must_use]
    pub fn scale_xy(sx: f32, sy: f32) -> Self {
        Self {
            m: [sx, 0.0, 0.0, sy, 0.0, 0.0],
        }
    }

    /// A rotation about the origin (clockwise on screen for positive angles).
    #[inline]
    #[must_use]
    pub fn rotate(angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        Self {
            m: [c, s, -s, c, 0.0, 0.0],
        }
    }

    /// A rotation about `center`.
    #[inline]
    #[must_use]
    pub fn rotate_about(angle: f32, center: Vec2) -> Self {
        Self::translate(-center)
            .then(&Self::rotate(angle))
            .then(&Self::translate(center))
    }

    /// A horizontal shear (`x += k * y`), used for synthetic italics.
    #[inline]
    #[must_use]
    pub fn skew_x(k: f32) -> Self {
        Self {
            m: [1.0, 0.0, k, 1.0, 0.0, 0.0],
        }
    }

    /// `self` applied first, then `next`.
    #[inline]
    #[must_use]
    pub fn then(&self, next: &Affine) -> Self {
        let [a1, b1, c1, d1, x1, y1] = self.m;
        let [a2, b2, c2, d2, x2, y2] = next.m;
        Self {
            m: [
                a2 * a1 + c2 * b1,
                b2 * a1 + d2 * b1,
                a2 * c1 + c2 * d1,
                b2 * c1 + d2 * d1,
                a2 * x1 + c2 * y1 + x2,
                b2 * x1 + d2 * y1 + y2,
            ],
        }
    }

    /// Transforms a point.
    #[inline]
    #[must_use]
    pub fn apply(&self, p: Vec2) -> Vec2 {
        let [a, b, c, d, tx, ty] = self.m;
        vec2(a * p.x + c * p.y + tx, b * p.x + d * p.y + ty)
    }

    /// Transforms a direction (ignores translation).
    #[inline]
    #[must_use]
    pub fn apply_vector(&self, v: Vec2) -> Vec2 {
        let [a, b, c, d, _, _] = self.m;
        vec2(a * v.x + c * v.y, b * v.x + d * v.y)
    }

    /// The average linear scale (`sqrt(|det|)`): target pixels per local unit.
    #[inline]
    #[must_use]
    pub fn scale_factor(&self) -> f32 {
        let [a, b, c, d, _, _] = self.m;
        (a * d - b * c).abs().sqrt()
    }

    /// The inverse, or `None` when singular.
    #[must_use]
    pub fn inverse(&self) -> Option<Affine> {
        let [a, b, c, d, tx, ty] = self.m;
        let det = a * d - b * c;
        if det.abs() < 1e-12 || !det.is_finite() {
            return None;
        }
        let inv = 1.0 / det;
        let (ia, ib, ic, id) = (d * inv, -b * inv, -c * inv, a * inv);
        Some(Self {
            m: [ia, ib, ic, id, -(ia * tx + ic * ty), -(ib * tx + id * ty)],
        })
    }

    /// The bounding box of `r` after the transform.
    #[must_use]
    pub fn apply_rect(&self, r: &Rect) -> Rect {
        let p0 = self.apply(r.min);
        let p1 = self.apply(vec2(r.max.x, r.min.y));
        let p2 = self.apply(vec2(r.min.x, r.max.y));
        let p3 = self.apply(r.max);
        Rect {
            min: p0.min(p1).min(p2.min(p3)),
            max: p0.max(p1).max(p2.max(p3)),
        }
    }

    /// True when every coefficient is finite.
    #[inline]
    #[must_use]
    pub fn is_finite(&self) -> bool {
        self.m.iter().all(|v| v.is_finite())
    }
}

/// A column-major 4x4 matrix for the 2.5D and mesh passes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4 {
    /// Columns, each `[x, y, z, w]`.
    pub cols: [[f32; 4]; 4],
}

impl Default for Mat4 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

/// A 3D vector.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    /// X (right).
    pub x: f32,
    /// Y (up).
    pub y: f32,
    /// Z (forward, away from the eye in the kit's camera convention).
    pub z: f32,
}

/// Shorthand for a [`Vec3`].
#[inline]
#[must_use]
pub const fn vec3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

impl Vec3 {
    /// Dot product.
    #[inline]
    #[must_use]
    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    /// Cross product.
    #[inline]
    #[must_use]
    pub fn cross(self, o: Vec3) -> Vec3 {
        vec3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    /// Length.
    #[inline]
    #[must_use]
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }
    /// Unit vector or zero.
    #[inline]
    #[must_use]
    pub fn normalize_or_zero(self) -> Vec3 {
        let l = self.length();
        if l > 1e-12 {
            self * (1.0 / l)
        } else {
            Vec3::default()
        }
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    #[inline]
    fn add(self, o: Vec3) -> Vec3 {
        vec3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for Vec3 {
    type Output = Vec3;
    #[inline]
    fn sub(self, o: Vec3) -> Vec3 {
        vec3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for Vec3 {
    type Output = Vec3;
    #[inline]
    fn mul(self, s: f32) -> Vec3 {
        vec3(self.x * s, self.y * s, self.z * s)
    }
}

impl Mat4 {
    /// The identity.
    pub const IDENTITY: Mat4 = Mat4 {
        cols: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };

    /// `self * o` (apply `o` first, then `self`).
    #[must_use]
    pub fn mul(&self, o: &Mat4) -> Mat4 {
        let mut r = [[0.0f32; 4]; 4];
        for (c, col) in r.iter_mut().enumerate() {
            for (row, v) in col.iter_mut().enumerate() {
                *v = (0..4).map(|k| self.cols[k][row] * o.cols[c][k]).sum();
            }
        }
        Mat4 { cols: r }
    }

    /// A translation.
    #[must_use]
    pub fn translation(t: Vec3) -> Mat4 {
        let mut m = Self::IDENTITY;
        m.cols[3] = [t.x, t.y, t.z, 1.0];
        m
    }

    /// A uniform scale.
    #[must_use]
    pub fn scale(s: f32) -> Mat4 {
        let mut m = Self::IDENTITY;
        m.cols[0][0] = s;
        m.cols[1][1] = s;
        m.cols[2][2] = s;
        m
    }

    /// A rotation about +Y (yaw) by `angle` radians.
    #[must_use]
    pub fn rotation_y(angle: f32) -> Mat4 {
        let (s, c) = angle.sin_cos();
        Mat4 {
            cols: [
                [c, 0.0, -s, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [s, 0.0, c, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    /// A left-handed view matrix (camera looks along +Z, +Y up) from `eye` towards `target`.
    #[must_use]
    pub fn look_at_lh(eye: Vec3, target: Vec3, up: Vec3) -> Mat4 {
        let f = (target - eye).normalize_or_zero();
        let s = up.cross(f).normalize_or_zero();
        let u = f.cross(s);
        Mat4 {
            cols: [
                [s.x, u.x, f.x, 0.0],
                [s.y, u.y, f.y, 0.0],
                [s.z, u.z, f.z, 0.0],
                [-s.dot(eye), -u.dot(eye), -f.dot(eye), 1.0],
            ],
        }
    }

    /// A left-handed perspective projection with depth in `0..1` (WebGPU convention).
    #[must_use]
    pub fn perspective_lh(fov_y: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
        let f = 1.0 / (fov_y * 0.5).tan();
        let range = far / (far - near);
        Mat4 {
            cols: [
                [f / aspect, 0.0, 0.0, 0.0],
                [0.0, f, 0.0, 0.0],
                [0.0, 0.0, range, 1.0],
                [0.0, 0.0, -range * near, 0.0],
            ],
        }
    }

    /// Transforms a point (w = 1) and returns clip-space `[x, y, z, w]`.
    #[must_use]
    pub fn project(&self, p: Vec3) -> [f32; 4] {
        let c = &self.cols;
        [
            c[0][0] * p.x + c[1][0] * p.y + c[2][0] * p.z + c[3][0],
            c[0][1] * p.x + c[1][1] * p.y + c[2][1] * p.z + c[3][1],
            c[0][2] * p.x + c[1][2] * p.y + c[2][2] * p.z + c[3][2],
            c[0][3] * p.x + c[1][3] * p.y + c[2][3] * p.z + c[3][3],
        ]
    }
}


}
use kit::{finite_or,vec2,Vec2,smoothstep};
const MAX_CROSS: usize = 32;
pub const FOCAL_PX: f32 = 900.0;
pub const EYE_M: f32 = 1.2;
pub const KAPPA_MAX: f32 = 0.035;
pub const KAPPA_MIN_SPEED: f32 = 3.0;
pub const GRID_SPACING_M: f32 = 4.0;
pub const GRID_FAR_M: f32 = 120.0;
pub const CURVE_DEPTH_M: f32 = 40.0;
pub fn line_offset(z: f32) -> f32 {
    FOCAL_PX * EYE_M / z.max(1e-3)
}

/// The depth whose ground line sits `offset` px under the horizon.
#[must_use]
pub fn depth_at(offset: f32) -> f32 {
    FOCAL_PX * EYE_M / offset.max(1e-3)
}

/// The path curvature (1/m) from the yaw rate and the speed, clamped ([`KAPPA_MAX`]).
#[must_use]
pub fn kappa(yaw_rate: f32, speed_ms: f32) -> f32 {
    let v = finite_or(speed_ms, 0.0).abs().max(KAPPA_MIN_SPEED);
    (finite_or(yaw_rate, 0.0) / v).clamp(-KAPPA_MAX, KAPPA_MAX)
}

/// Sideways screen shift (px) of the ground at depth `z` on a path of curvature `kappa`: the
/// ground offset `kappa z^2 / 2` projected, `f kappa z / 2`.
#[must_use]
pub fn curve_shift(kappa: f32, z: f32) -> f32 {
    FOCAL_PX * kappa * z * 0.5
}

/// The depths of the cross lines in a band `band_px` deep, nearest first, for a scroll
/// `distance` metres: lines every [`GRID_SPACING_M`] on the ground, so they move with the car and
/// stand still when it is parked. Writes into `out` and returns how many.
pub fn cross_lines(distance: f32, band_px: f32, out: &mut [f32]) -> usize {
    let near = depth_at(band_px);
    let phase = finite_or(distance, 0.0).rem_euclid(GRID_SPACING_M);
    // The first line at or beyond `near`.
    let mut z = GRID_SPACING_M - phase;
    while z < near {
        z += GRID_SPACING_M;
    }
    let mut n = 0;
    while z <= GRID_FAR_M && n < out.len() {
        out[n] = z;
        n += 1;
        z += GRID_SPACING_M;
    }
    n
}


pub const PITCH: f32 = 4.;

/// Place an edge on the raster. Round halves towards the following line
/// on both sides of zero, like the board's snap function.
pub fn snap(y: f32) -> f32 {
    (finite_or(y, 0.) / PITCH + 0.5).floor() * PITCH
}

/// Two adjacent scans share the original light. The first moment of that
/// pair preserves the position of the road line as well as its brightness.
pub fn scan_pair(y: f32) -> [(f32, f32); 2] {
    let lines = finite_or(y, 0.) / PITCH;
    let low = lines.floor();
    let share = lines - low;
    [(low * PITCH, 1. - share), ((low + 1.) * PITCH, share)]
}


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
    let mut depths = [0.; MAX_CROSS];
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


fn main() {
    for hood in [false,true] {
        let win=Window::new(hood);
        for bend in [0.,0.01,0.035] {
            println!("window {} {} {} {}",hood,bend,win.edge,win.bottom);
            for ray in -16..=16 {
                let mut work=[Vec2::ZERO;ROWS+2];
                trace(win,ray,bend,|points|{
                    print!("ray");
                    for v in chords(points,&mut work) {print!(" {:.3} {:.3}",v.x,v.y);}
                    println!();
                }, |_|{});
            }
            let rows=road_scans(1.5,moving_contrast(42.,1./60.),win.bottom);
            for (i,v) in rows.iter().enumerate(){
                if *v>0. {
                    let y=i as f32*PITCH;
                    println!("scan {} {} {:.7}",y,win.width_at(y+2.),v);
                }
            }
        }
        let mut max_error=0_f32;
        let mut edge_error=0_f32;
        for step in 0..=1000 {
            let m=step as f32 / 1000.;
            let y=100.+(win.bottom-104.)*m;
            let rows=scans(&[depth_at(y)],1.,win.bottom);
            let centre:f32=rows.iter().enumerate().map(|(k,&v)|(k as f32+0.5)*PITCH*v).sum();
            max_error=max_error.max((centre-y).abs());
            let y=win.bottom+4.*m-2.;
            let pos=8.-depth_at(y);
            let rows=road_scans(pos,1.,win.bottom);
            let value=rows[win.bottom as usize/4-1];
            edge_error=edge_error.max((value+m-1.).abs());
            if step%250==0{println!("exit {} {} {:.6}",hood,y,value);}
        }
        assert!(max_error<0.0001 && edge_error<0.0001);
        println!("error {} {max_error:.8} {edge_error:.8}",hood);
    }
}