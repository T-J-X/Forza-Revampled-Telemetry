//! The drift coupé of DriftGlass, sculpted for one view: straight down.
//!
//! The camera never leaves the vertical, so the whole car is a set of height fields. One smooth
//! outer surface ([`Car::skin`]) carries the bonnet, fenders, cabin and deck; every panel is a
//! region of that surface with its own border, so shut lines are real gaps with rounded edges, and
//! glass, lamps and vents sit in real openings. Parts that stand clear of the skin (wing, mirrors,
//! splitter, skirts, diffuser, exhaust) are their own fields.
//!
//! Units are the car's own px, 80 to the metre, x right, y **down**, z up from the road; the nose
//! points up the screen (−y). The body is 4.41 m long and 1.94 m over the rear flares, which is the
//! footprint the cluster draws its drift lines from. Proportions follow overhead pictures of
//! front-engined GT3 and drift coupés (bonnet a third of the length, roof 0.6 of the width, a wing
//! as wide as the car); no maker's panel is copied.
//!
//! This file knows nothing of Blender or the hero library, so its shapes can be tested, and drawn
//! by a small previewer, without a GPU.
use std::collections::HashMap;
use std::f64::consts::TAU;
use std::sync::Arc;

/// Car px per metre.
pub const PX_PER_M: f64 = 80.0;
/// Where the roof's centre is (car px): the cluster turns the car about it, so the gear numeral on
/// the roof never moves.
pub const PIVOT: [f64; 2] = [0.0, 26.0];
/// The front wheels' steering axis (car px, right side; the left is mirrored).
pub const FRONT_WHEEL: [f64; 2] = [67.0, -108.0];
/// A tyre's width and outer diameter seen from above (265/35 R18).
pub const TYRE: [f64; 2] = [21.0, 51.0];
/// The front wheels' negative camber, degrees: a drift car runs about this much, and it is why a
/// rim shows from straight above. The wheel's outer face leans up by it.
pub const CAMBER: f64 = 6.0;
/// A kerb's width (0.55 m) and the length of one repeat: red, white, red, white, 0.65 m each.
pub const KERB: [f64; 2] = [44.0, 208.0];

/// What a surface is made of. The recipe turns each into a hero material.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Finish {
    /// The body's metallic lacquer.
    Paint,
    /// Forged carbon under clear coat: bonnet, boot, wing, splitter.
    Forged,
    /// The roof's carbon, kept darker and calmer: the gear numeral stands on it.
    Roof,
    /// Satin black composite: splitter, skirts, diffuser, louvres.
    Satin,
    /// Dark glass.
    Glass,
    /// A roll-cage tube or the dash top, seen through the glass.
    Cage,
    /// Black that returns no light: gaps and openings.
    Void,
    /// Turned or milled aluminium: pins, wing stays.
    Alloy,
    /// A headlamp's daytime light.
    Daylight,
    /// A chromed reflector.
    Reflector,
    /// A tail lamp's red lens.
    TailLens,
    /// The light guide inside a tail lamp.
    TailLight,
    /// Heat-stained titanium: the exhaust.
    Titanium,
    /// Tyre rubber.
    Rubber,
    /// A kerb's red paint.
    KerbRed,
    /// A kerb's white paint.
    KerbWhite,
}

impl Finish {
    /// Every finish.
    pub const ALL: [Self; 16] = [
        Self::Paint,
        Self::Forged,
        Self::Roof,
        Self::Satin,
        Self::Glass,
        Self::Cage,
        Self::Void,
        Self::Alloy,
        Self::Daylight,
        Self::Reflector,
        Self::TailLens,
        Self::TailLight,
        Self::Titanium,
        Self::Rubber,
        Self::KerbRed,
        Self::KerbWhite,
    ];
}

/// A height-field part: where it is, how high, and what it is made of.
pub struct Panel {
    /// Name, also the Blender object's.
    pub name: &'static str,
    /// `[x0, y0, x1, y1]`, car px.
    pub bounds: [f64; 4],
    /// Mesh step, car px.
    pub step: f64,
    /// Height the border walls run down to.
    pub floor: f64,
    /// Finish per slot. Slot 0 is the top unless [`Panel::slot`] says otherwise; the last slot is
    /// the border walls.
    pub finish: Vec<Finish>,
    field: Field,
    height: Height,
    slot: Slot,
}

type Field = Box<dyn Fn(f64, f64) -> f64 + Send + Sync>;
type Height = Box<dyn Fn(f64, f64, f64) -> f64 + Send + Sync>;
// The width of a light guide is smaller than two car pixels. Colouring whole cells
// leaves four-pixel steps in a 5K render. Clip the finish to its own curve instead.
type Inset = Box<dyn Fn(f64, f64, f64) -> f64 + Send + Sync>;

enum Slot {
    Plain,
    Cell(Box<dyn Fn(f64, f64, f64) -> u8 + Send + Sync>),
    // Positive inside. In order of precedence, starting with material 1.
    Insets(Vec<Inset>),
}

impl Slot {
    fn at(&self, x: f64, y: f64, d: f64) -> u8 {
        match self {
            Self::Plain => 0,
            Self::Cell(f) => f(x, y, d),
            Self::Insets(fields) => fields
                .iter()
                .position(|f| f(x, y, d) > 0.0)
                .map_or(0, |i| (i + 1) as u8),
        }
    }
}

/// A triangle-and-quad mesh in car px: the shape `hero::geom::Mesh` takes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cast {
    /// Vertices.
    pub verts: Vec<[f32; 3]>,
    /// Faces, counter-clockwise once Blender's y points up.
    pub faces: Vec<Vec<u32>>,
    /// Slot per face.
    pub mats: Vec<u8>,
}

/// What a part is at one point, for the tests: a render reads it from the mesh.
#[cfg(test)]
impl Panel {
    /// Signed distance to the nearest border, positive inside.
    fn inside(&self, x: f64, y: f64) -> f64 {
        let [x0, y0, x1, y1] = self.bounds;
        if x < x0 || y < y0 || x > x1 || y > y1 {
            return -1.0;
        }
        (self.field)(x, y)
    }

    /// Height of the top at a point `d` px in from the border.
    fn top(&self, x: f64, y: f64, d: f64) -> f64 {
        (self.height)(x, y, d)
    }

    /// The finish at a point `d` px in from the border.
    fn finish_at(&self, x: f64, y: f64, d: f64) -> Finish {
        let i = usize::from(self.slot.at(x, y, d));
        self.finish.get(i).copied().unwrap_or(Finish::Void)
    }
}

impl Panel {
    /// The part as a mesh: a grid over the bounds, cells on the border clipped to it, and walls
    /// from the border down to [`Panel::floor`].
    #[must_use]
    pub fn cast(&self) -> Cast {
        let [x0, y0, x1, y1] = self.bounds;
        let step = self.step.max(0.05);
        let nx = ((x1 - x0) / step).ceil() as usize;
        let ny = ((y1 - y0) / step).ceil() as usize;
        let at = |i: usize, j: usize| [x0 + i as f64 * step, y0 + j as f64 * step];
        let mut d = Vec::with_capacity((nx + 1) * (ny + 1));
        for j in 0..=ny {
            for i in 0..=nx {
                let [x, y] = at(i, j);
                d.push((self.field)(x, y));
            }
        }
        let id = |i: usize, j: usize| j * (nx + 1) + i;
        let wall = u8::try_from(self.finish.len().saturating_sub(1)).unwrap_or(0);
        let mut out = Cast::default();
        // A vertex is a grid corner (a, a) or a border crossing on the grid edge (a, b), a < b.
        let mut index: HashMap<(usize, usize), u32> = HashMap::new();
        // Walls have their own top vertices, so smooth shading never smears the border.
        let mut walls: HashMap<u32, [u32; 2]> = HashMap::new();
        let mut poly: Vec<(u32, bool)> = Vec::with_capacity(8);
        for j in 0..ny {
            for i in 0..nx {
                let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
                if c.iter().all(|&(a, b)| d[id(a, b)] <= 0.0) {
                    continue;
                }
                poly.clear();
                for k in 0..4 {
                    let (p, q) = (c[k], c[(k + 1) % 4]);
                    let (ip, iq) = (id(p.0, p.1), id(q.0, q.1));
                    let (dp, dq) = (d[ip], d[iq]);
                    let (pp, pq) = (at(p.0, p.1), at(q.0, q.1));
                    if dp > 0.0 {
                        let v = *index.entry((ip, ip)).or_insert_with(|| {
                            let z = (self.height)(pp[0], pp[1], dp);
                            push(&mut out.verts, pp[0], pp[1], z)
                        });
                        poly.push((v, false));
                    }
                    if (dp > 0.0) != (dq > 0.0) {
                        let t = (dp / (dp - dq)).clamp(0.0, 1.0);
                        let x = pp[0] + (pq[0] - pp[0]) * t;
                        let y = pp[1] + (pq[1] - pp[1]) * t;
                        let v = *index.entry((ip.min(iq), ip.max(iq))).or_insert_with(|| {
                            let z = (self.height)(x, y, 0.0);
                            push(&mut out.verts, x, y, z)
                        });
                        poly.push((v, true));
                    }
                }
                if poly.len() < 3 {
                    continue;
                }
                for k in 0..poly.len() {
                    let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                    if a.1 && b.1 && wall > 0 {
                        let mut down = |v: u32| {
                            *walls.entry(v).or_insert_with(|| {
                                let [x, y, z] = out.verts[v as usize];
                                out.verts.push([x, y, z]);
                                out.verts.push([x, y, self.floor as f32]);
                                let n = out.verts.len() as u32;
                                [n - 2, n - 1]
                            })
                        };
                        let ([ta, wa], [tb, wb]) = (down(a.0), down(b.0));
                        out.faces.push(vec![ta, tb, wb, wa]);
                        out.mats.push(wall);
                    }
                }
                let [mx, my] = [x0 + (i as f64 + 0.5) * step, y0 + (j as f64 + 0.5) * step];
                let m = if matches!(self.slot, Slot::Cell(_)) {
                    self.slot.at(mx, my, (self.field)(mx, my).max(0.0))
                } else {
                    0
                };
                // Blender's y points up, so the order turns round.
                out.faces.push(poly.iter().rev().map(|v| v.0).collect());
                out.mats.push(m);
            }
        }
        if let Slot::Insets(fields) = &self.slot {
            for (i, field) in fields.iter().enumerate() {
                out.inset((i + 1) as u8, &self.field, field);
            }
        }
        out
    }
}

impl Cast {
    /// Cut only the remaining glass. Both sides of each cut and the neighbouring cell
    /// share a vertex, so the curved surface keeps a continuous normal across the seam.
    fn inset(&mut self, slot: u8, lens: &Field, field: &Inset) {
        let distance: Vec<_> = self
            .verts
            .iter()
            .map(|&[x, y, _]| {
                let (x, y) = (f64::from(x), f64::from(y));
                field(x, y, lens(x, y))
            })
            .collect();
        let mut cuts = HashMap::new();
        for i in 0..self.faces.len() {
            if self.mats[i] != 0 {
                continue;
            }
            let face = &self.faces[i];
            let lit = |v: u32| distance[v as usize] > 0.0;
            if !face.iter().copied().any(lit) {
                continue;
            }
            if face.iter().copied().all(lit) {
                self.mats[i] = slot;
                continue;
            }
            let (mut glass, mut light) = (Vec::new(), Vec::new());
            for (a, b) in face.iter().copied().zip(face.iter().copied().cycle().skip(1)) {
                if lit(a) {
                    light.push(a);
                } else {
                    glass.push(a);
                }
                if lit(a) == lit(b) {
                    continue;
                }
                let cross = *cuts.entry((a.min(b), a.max(b))).or_insert_with(|| {
                    let (da, db) = (distance[a as usize], distance[b as usize]);
                    let t = (da / (da - db)) as f32;
                    let (p, q) = (self.verts[a as usize], self.verts[b as usize]);
                    let at = std::array::from_fn(|j| p[j] + t * (q[j] - p[j]));
                    if at == p {
                        return a;
                    }
                    if at == q {
                        return b;
                    }
                    let v = self.verts.len() as u32;
                    self.verts.push(at);
                    v
                });
                glass.push(cross);
                light.push(cross);
            }
            for f in [&mut glass, &mut light] {
                f.dedup();
                if f.len() > 1 && f.first() == f.last() {
                    f.pop();
                }
            }
            if glass.len() < 3 {
                self.faces[i] = light;
                self.mats[i] = slot;
            } else {
                self.faces[i] = glass;
                if light.len() >= 3 {
                    self.faces.push(light);
                    self.mats.push(slot);
                }
            }
        }
    }
}

fn push(verts: &mut Vec<[f32; 3]>, x: f64, y: f64, z: f64) -> u32 {
    verts.push([x as f32, y as f32, z as f32]);
    (verts.len() - 1) as u32
}

// ---------------------------------------------------------------------------------------------
// Curves and fields
// ---------------------------------------------------------------------------------------------

/// A natural cubic spline through `(t, value)` knots: curvature is continuous, so reflections run
/// over the knots without a kink. Held flat outside its ends.
#[derive(Debug, Clone)]
struct Spline {
    t: Vec<f64>,
    v: Vec<f64>,
    m: Vec<f64>,
}

impl Spline {
    fn new(knots: &[[f64; 2]]) -> Self {
        let n = knots.len();
        let t: Vec<f64> = knots.iter().map(|k| k[0]).collect();
        let v: Vec<f64> = knots.iter().map(|k| k[1]).collect();
        let mut m = vec![0.0; n];
        if n > 2 {
            // Thomas algorithm for the second derivatives.
            let mut c = vec![0.0; n];
            let mut d = vec![0.0; n];
            for i in 1..n - 1 {
                let (h0, h1) = (t[i] - t[i - 1], t[i + 1] - t[i]);
                let rhs = 6.0 * ((v[i + 1] - v[i]) / h1 - (v[i] - v[i - 1]) / h0);
                let w = 2.0 * (h0 + h1) - h0 * c[i - 1];
                c[i] = h1 / w;
                d[i] = (rhs - h0 * d[i - 1]) / w;
            }
            for i in (1..n - 1).rev() {
                m[i] = d[i] - c[i] * m[i + 1];
            }
        }
        Self { t, v, m }
    }

    fn at(&self, x: f64) -> f64 {
        let n = self.t.len();
        if n == 0 {
            return 0.0;
        }
        if x <= self.t[0] {
            return self.v[0];
        }
        if x >= self.t[n - 1] {
            return self.v[n - 1];
        }
        let i = self.t.partition_point(|&k| k <= x).clamp(1, n - 1);
        let h = self.t[i] - self.t[i - 1];
        let a = (self.t[i] - x) / h;
        let b = 1.0 - a;
        a * self.v[i - 1]
            + b * self.v[i]
            + ((a * a * a - a) * self.m[i - 1] + (b * b * b - b) * self.m[i]) * h * h / 6.0
    }
}

/// A closed polygon with its distance field.
#[derive(Debug, Clone)]
pub struct Loop {
    /// The vertices.
    pub points: Vec<[f64; 2]>,
}

impl Loop {
    /// A polygon whose corner `[x, y, r]` is rounded to radius `r` (0 = sharp, or a point on a
    /// curve).
    fn rounded(corners: &[[f64; 3]]) -> Self {
        let n = corners.len();
        let mut points = Vec::with_capacity(n * 6);
        for i in 0..n {
            let (a, b, c) = (corners[(i + n - 1) % n], corners[i], corners[(i + 1) % n]);
            let (ux, uy) = (a[0] - b[0], a[1] - b[1]);
            let (vx, vy) = (c[0] - b[0], c[1] - b[1]);
            let (lu, lv) = (ux.hypot(uy), vx.hypot(vy));
            if b[2] <= 0.0 || lu < 1e-6 || lv < 1e-6 {
                points.push([b[0], b[1]]);
                continue;
            }
            let cos = ((ux * vx + uy * vy) / (lu * lv)).clamp(-1.0, 1.0);
            let half = cos.acos() * 0.5;
            let cut = (b[2] / half.tan().max(1e-3)).min(0.5 * lu.min(lv));
            let p = [b[0] + ux / lu * cut, b[1] + uy / lu * cut];
            let q = [b[0] + vx / lv * cut, b[1] + vy / lv * cut];
            for k in 0..=8 {
                let t = f64::from(k) / 8.0;
                let s = 1.0 - t;
                points.push([
                    s * s * p[0] + 2.0 * s * t * b[0] + t * t * q[0],
                    s * s * p[1] + 2.0 * s * t * b[1] + t * t * q[1],
                ]);
            }
        }
        Self { points }
    }

    /// The mirror-symmetric closed curve whose right half runs through `half`, from the nose's
    /// centre to the tail's.
    fn symmetric(half: &[[f64; 2]], per: usize) -> Self {
        let mut ring: Vec<[f64; 2]> = half.to_vec();
        ring.extend(
            half.iter()
                .rev()
                .skip(1)
                .take(half.len().saturating_sub(2))
                .map(|p| [-p[0], p[1]]),
        );
        Self::smooth(&ring, per)
    }

    /// The closed curve through every point of `ring`, `per` steps between two points.
    fn smooth(ring: &[[f64; 2]], per: usize) -> Self {
        let n = ring.len();
        // A spline in chord length over the ring and a few points past each end, so the closing
        // point is as smooth as the others.
        let wrap = 6usize.min(n);
        let run: Vec<[f64; 2]> = (0..n + 2 * wrap).map(|i| ring[(i + n - wrap) % n]).collect();
        let mut t = vec![0.0; run.len()];
        for i in 1..run.len() {
            t[i] = t[i - 1] + (run[i][0] - run[i - 1][0]).hypot(run[i][1] - run[i - 1][1]);
        }
        let xs: Vec<[f64; 2]> = t.iter().zip(&run).map(|(&t, p)| [t, p[0]]).collect();
        let ys: Vec<[f64; 2]> = t.iter().zip(&run).map(|(&t, p)| [t, p[1]]).collect();
        let (sx, sy) = (Spline::new(&xs), Spline::new(&ys));
        let mut points = Vec::with_capacity(n * per);
        for i in wrap..wrap + n {
            for k in 0..per {
                let u = t[i] + (t[i + 1] - t[i]) * k as f64 / per as f64;
                points.push([sx.at(u), sy.at(u)]);
            }
        }
        Self { points }
    }

    /// Signed distance to the border, positive inside.
    #[must_use]
    pub fn depth(&self, x: f64, y: f64) -> f64 {
        let n = self.points.len();
        let (mut best, mut inside) = (f64::MAX, false);
        let mut a = match self.points.last() {
            Some(p) => *p,
            None => return -1.0,
        };
        for &b in &self.points[..n] {
            let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
            let (wx, wy) = (x - a[0], y - a[1]);
            let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-12)).clamp(0.0, 1.0);
            let (dx, dy) = (wx - ex * t, wy - ey * t);
            best = best.min(dx * dx + dy * dy);
            if (a[1] > y) != (b[1] > y) && x < ex * (y - a[1]) / (b[1] - a[1]) + a[0] {
                inside = !inside;
            }
            a = b;
        }
        if inside {
            best.sqrt()
        } else {
            -best.sqrt()
        }
    }

    /// `[x0, y0, x1, y1]` grown by `pad`.
    fn bounds(&self, pad: f64) -> [f64; 4] {
        let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        for p in &self.points {
            b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
        }
        [b[0] - pad, b[1] - pad, b[2] + pad, b[3] + pad]
    }

    /// The same loop mirrored in x.
    fn mirrored(&self) -> Self {
        Self {
            points: self.points.iter().rev().map(|p| [-p[0], p[1]]).collect(),
        }
    }
}

/// Distance from a point to a segment.
fn segment(x: f64, y: f64, a: [f64; 2], b: [f64; 2]) -> f64 {
    let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
    let (wx, wy) = (x - a[0], y - a[1]);
    let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-12)).clamp(0.0, 1.0);
    (wx - ex * t).hypot(wy - ey * t)
}

/// An open curve through every point of `knots`, eight steps between two points.
fn curve(knots: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut t = vec![0.0; knots.len()];
    for i in 1..knots.len() {
        t[i] = t[i - 1] + (knots[i][0] - knots[i - 1][0]).hypot(knots[i][1] - knots[i - 1][1]);
    }
    let axis = |k: usize| Spline::new(&t.iter().zip(knots).map(|(&t, p)| [t, p[k]]).collect::<Vec<_>>());
    let (xs, ys) = (axis(0), axis(1));
    let steps = 8 * knots.len().saturating_sub(1);
    let end = t.last().copied().unwrap_or(0.0);
    (0..=steps)
        .map(|i| end * i as f64 / steps.max(1) as f64)
        .map(|u| [xs.at(u), ys.at(u)])
        .collect()
}

/// Distance from a point to a polyline.
fn polyline(x: f64, y: f64, p: &[[f64; 2]]) -> f64 {
    p.windows(2).map(|s| segment(x, y, s[0], s[1])).fold(f64::MAX, f64::min)
}

/// Smooth minimum of several surfaces: they meet in a rounded corner about `k` px across, with
/// every derivative continuous.
fn soft_min(v: &[f64], k: f64) -> f64 {
    let low = v.iter().copied().fold(f64::MAX, f64::min);
    let sum: f64 = v.iter().map(|x| (-(x - low) / k).exp()).sum();
    low - k * sum.ln()
}

/// Smooth maximum of two surfaces.
fn soft_max(a: f64, b: f64, k: f64) -> f64 {
    -soft_min(&[-a, -b], k)
}

/// 0 below `a`, 1 above `b`, with zero slope and curvature at both ends.
fn ease(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// A bump of height 1 at `c`, down to 0 at `c ± w`, curvature continuous.
fn bump(c: f64, w: f64, x: f64) -> f64 {
    let u = ((x - c) / w).clamp(-1.0, 1.0);
    let q = 1.0 - u * u;
    q * q * q
}

/// How far a shoulder of size `r` has dropped `d` px in from the edge: nothing at `r`, all of `r`
/// at the edge, where it stands vertical. Superelliptic, so it leaves the flat without a line.
fn shoulder(d: f64, r: f64) -> f64 {
    const P: f64 = 2.5;
    let u = ((r - d) / r).clamp(0.0, 1.0);
    r * (1.0 - (1.0 - u.powf(P)).max(0.0).powf(1.0 / P))
}

/// How far a rounded edge of radius `r` stands below the face, `d` px in from the border.
fn edge(d: f64, r: f64) -> f64 {
    let u = (r - d).clamp(0.0, r);
    r - (r * r - u * u).max(0.0).sqrt()
}

// ---------------------------------------------------------------------------------------------
// The car
// ---------------------------------------------------------------------------------------------

/// Half the gap between two panels. Thin on purpose: one car px is 13 mm, a real gap is 4 mm, and a
/// line of 2 px reads as ink at the dash's own size (look test 1). A panel ends sharp at it: a real
/// edge is 2 mm round, and any rounding the mesh can hold mirrors the whole studio, so that a light
/// line runs round every panel and the car looks drawn (look test 2).
const GAP: f64 = 0.14;
/// Half the width of a line pressed through the paint: door cuts, flap, bumper joints, flare joint.
const CUT: f64 = 0.2;

/// The body: its lines and the borders of its panels.
#[derive(Debug)]
pub struct Car {
    /// Plan view of the body, without splitter, skirts, mirrors and wing.
    pub outline: Loop,
    centre: Spline,
    crown: Spline,
    roll: Spline,
    belt: Spline,
    roofline: Spline,
    bonnet: Loop,
    windscreen: Loop,
    roof: Loop,
    rear_screen: Loop,
    boot: Loop,
    door_glass: Loop,
    quarter_glass: Loop,
    headlamp: Loop,
    tail_lamp: Loop,
    vent: Loop,
}

/// The windscreen's base: how far down the car the cowl lies, `ax` px from the centre line.
fn cowl(ax: f64) -> f64 {
    -66.0 + 17.0 * (ax / 58.0).powf(2.1)
}

/// The rear screen's base.
fn deck(ax: f64) -> f64 {
    118.0 - 12.0 * (ax / 56.0).powi(2)
}

impl Default for Car {
    fn default() -> Self {
        Self::new()
    }
}

impl Car {
    /// The one coupé.
    #[must_use]
    pub fn new() -> Self {
        let outline = Loop::symmetric(
            &[
                [0.0, -180.0],
                [18.0, -179.4],
                [36.0, -176.6],
                [52.0, -171.2],
                [63.0, -163.0],
                [70.0, -152.0],
                [74.0, -139.0],
                [75.8, -124.0],
                [76.0, -108.0],
                [75.2, -93.0],
                [72.6, -82.0],
                [69.6, -73.0],
                [68.2, -60.0],
                [67.6, -35.0],
                [67.6, 0.0],
                [68.2, 28.0],
                [70.0, 46.0],
                [73.4, 62.0],
                [76.4, 80.0],
                [77.6, 98.0],
                [77.4, 114.0],
                [75.8, 130.0],
                [72.4, 145.0],
                [66.6, 157.0],
                [57.0, 165.4],
                [42.0, 170.4],
                [20.0, 172.6],
                [0.0, 173.0],
            ],
            8,
        );
        // Arcs across the car as corner lists: `f(ax)` from the left edge to the right.
        let across = |half: f64, n: usize, f: &dyn Fn(f64) -> f64| -> Vec<[f64; 3]> {
            (0..=2 * n)
                .map(|i| {
                    let x = half * (i as f64 / n as f64 - 1.0);
                    [x, f(x.abs()), 0.0]
                })
                .collect()
        };
        let with = |top: Vec<[f64; 3]>, right: &[[f64; 3]], bottom: Vec<[f64; 3]>| -> Loop {
            let mut c = top;
            c.extend_from_slice(right);
            c.extend(bottom.into_iter().rev());
            c.extend(right.iter().rev().map(|p| [-p[0], p[1], p[2]]));
            Loop::rounded(&c)
        };
        let bonnet = with(
            across(34.0, 20, &|a| -166.5 + 5.4 * (a / 34.0).powi(2)),
            &[
                [43.5, -156.0, 7.0],
                [50.0, -132.0, 0.0],
                [54.6, -104.0, 0.0],
                [57.2, -76.0, 0.0],
                [58.6, cowl(58.6) - 1.2, 2.5],
            ],
            across(52.0, 28, &|a| cowl(a) - 1.2),
        );
        let windscreen = with(
            across(37.0, 20, &|a| -13.0 + 5.5 * (a / 44.0).powi(2)),
            &[
                [43.4, -8.4, 4.0],
                [47.2, -18.0, 0.0],
                [51.0, -31.0, 0.0],
                [54.4, cowl(54.4) + 4.6, 3.0],
            ],
            across(48.0, 26, &|a| cowl(a) + 4.6),
        );
        let roof = with(
            across(38.0, 20, &|a| -11.2 + 5.5 * (a / 44.0).powi(2)),
            &[
                [44.2, -5.2, 4.5],
                [44.9, 12.0, 0.0],
                [44.8, 40.0, 0.0],
                [43.6, 67.0, 4.5],
            ],
            across(37.0, 14, &|a| 68.2 - 1.0 * (a / 44.0).powi(2)),
        );
        let rear_screen = with(
            across(37.0, 14, &|a| 70.4 - 1.0 * (a / 44.0).powi(2)),
            &[
                [43.6, 69.4, 3.5],
                [45.0, 80.0, 0.0],
                [47.0, 96.0, 0.0],
                [48.2, deck(48.2) - 4.0, 4.0],
            ],
            across(41.0, 18, &|a| deck(a) - 4.0),
        );
        let boot = with(
            across(43.0, 18, &|a| deck(a) + 1.6),
            &[
                [50.0, deck(50.0) + 1.6, 3.0],
                [51.6, 130.0, 0.0],
                [50.4, 150.0, 0.0],
                [46.6, 162.6, 6.0],
            ],
            across(36.0, 12, &|a| 164.6 - 1.4 * (a / 36.0).powi(2)),
        );
        let door_glass = Loop::rounded(&[
            [58.4, -34.0, 0.8],
            [59.0, -10.0, 0.0],
            [59.0, 10.0, 0.0],
            [58.7, 33.6, 0.8],
            [49.9, 33.6, 0.8],
            [50.0, 10.0, 0.0],
            [51.6, -9.0, 3.0],
        ]);
        let quarter_glass = Loop::rounded(&[
            [58.6, 36.4, 0.8],
            [57.8, 58.0, 0.0],
            [56.4, 74.0, 0.0],
            [55.0, 82.0, 1.4],
            [50.4, 69.0, 3.0],
            [49.8, 52.0, 0.0],
            [49.9, 36.4, 0.8],
        ]);
        // A radius longer than its sides turns a run of corners into one smooth curve.
        const FLOW: f64 = 60.0;
        let headlamp = Loop::rounded(&[
            [37.0, -167.6, 1.6],
            [51.4, -164.0, FLOW],
            [62.4, -154.8, FLOW],
            [68.8, -142.6, FLOW],
            [70.8, -126.6, 1.4],
            [66.2, -128.4, 1.2],
            [61.8, -140.2, FLOW],
            [54.2, -150.2, FLOW],
            [46.0, -156.6, FLOW],
            [38.0, -160.4, 1.6],
        ]);
        let tail_lamp = Loop::rounded(&[
            [53.6, 162.4, 1.4],
            [59.4, 159.4, FLOW],
            [66.0, 152.4, FLOW],
            [71.2, 139.6, FLOW],
            [73.0, 124.4, 1.2],
            [69.4, 124.0, 1.2],
            [66.6, 136.0, FLOW],
            [61.4, 146.0, FLOW],
            [53.6, 153.2, 1.4],
        ]);
        let vent = Loop::rounded(&[
            [23.0, -138.0, 2.0],
            [38.5, -143.0, 2.6],
            [46.5, -115.5, 2.6],
            [29.5, -107.5, 2.0],
        ]);
        Self {
            outline,
            centre: Spline::new(&[
                [-182.0, 44.0],
                [-172.0, 51.0],
                [-158.0, 56.5],
                [-136.0, 62.0],
                [-108.0, 67.0],
                [-78.0, 71.5],
                [-50.0, 74.5],
                [0.0, 76.5],
                [60.0, 78.5],
                [104.0, 80.5],
                [136.0, 82.0],
                [156.0, 84.4],
                [166.0, 85.0],
                [175.0, 83.0],
            ]),
            crown: Spline::new(&[
                [-182.0, 6.0],
                [-150.0, 7.5],
                [-100.0, 7.0],
                [-40.0, 5.0],
                [40.0, 5.0],
                [110.0, 6.5],
                [175.0, 9.0],
            ]),
            roll: Spline::new(&[
                [-182.0, 27.0],
                [-164.0, 22.0],
                [-140.0, 16.0],
                [-108.0, 13.0],
                [-76.0, 11.0],
                [-20.0, 9.5],
                [30.0, 9.5],
                [70.0, 12.0],
                [104.0, 14.0],
                [140.0, 13.0],
                [175.0, 12.0],
            ]),
            belt: Spline::new(&[
                [-66.0, 59.0],
                [-36.0, 60.2],
                [0.0, 60.8],
                [36.0, 60.4],
                [70.0, 58.8],
                [96.0, 56.2],
                [122.0, 52.0],
            ]),
            roofline: Spline::new(&[
                [-40.0, 101.0],
                [-14.0, 104.0],
                [12.0, 105.4],
                [36.0, 105.2],
                [66.0, 102.6],
                [96.0, 97.5],
            ]),
            bonnet,
            windscreen,
            roof,
            rear_screen,
            boot,
            door_glass,
            quarter_glass,
            headlamp,
            tail_lamp,
            vent,
        }
    }

    /// The body without its cabin: bonnet, fenders, doors and deck, rolled over at the outline.
    fn body(&self, x: f64, y: f64) -> f64 {
        let ax = x.abs();
        let d = self.outline.depth(x, y).max(0.0);
        let front = 7.6 * bump(-121.0, 62.0, y) * (-((ax - 60.5) / 13.0).powi(2)).exp();
        let rear = 8.2 * bump(97.0, 66.0, y) * (-((ax - 62.0) / 13.5).powi(2)).exp();
        // The bonnet's raised spine: two creases that open from the nose to the cowl.
        let crease = 9.5 + 11.0 * ((y + 166.0) / 100.0).clamp(0.0, 1.2);
        let length = ease(-171.0, -140.0, y) * (1.0 - ease(-60.0, -30.0, y));
        let spine = 2.4 * length * (1.0 - ease(crease - 1.4, crease + 2.0, ax));
        // ...and a shallow valley between it and each fender.
        let valley = -1.6 * length * (-((ax - 40.0) / 9.0).powi(2)).exp();
        // A tail lip along the trailing edge of the boot.
        let lip = 3.2 * ease(150.0, 167.0, y) * (1.0 - ease(44.0, 66.0, ax));
        self.centre.at(y) - self.crown.at(y) * (ax / 76.0).powf(2.4) + front + rear + spine + valley + lip
            - shoulder(d, self.roll.at(y))
    }

    /// The cabin: screens, roof and side glass meeting in rounded pillars.
    fn cabin(&self, x: f64, y: f64) -> f64 {
        let ax = x.abs();
        let f = y - cowl(ax);
        let front = 74.6 + 0.62 * f - 0.0017 * f.max(0.0).powi(2);
        let r = deck(ax) - y;
        let rear = 80.8 + 0.53 * r - 0.0019 * r.max(0.0).powi(2);
        let roof = self.roofline.at(y) - 4.8 * (ax / 46.0).powf(2.2);
        let s = self.belt.at(y) - ax;
        let side = 73.6 + 2.25 * s - 0.018 * s.max(0.0).powi(2);
        soft_min(&[front, rear, roof, side], 1.5)
    }

    /// The outer surface everything is cut from.
    #[must_use]
    pub fn skin(&self, x: f64, y: f64) -> f64 {
        soft_max(self.body(x, y), self.cabin(x, y), 0.45)
    }

    /// The louvre slots over each front wheel.
    fn slots(x: f64, y: f64) -> f64 {
        let ax = x.abs();
        (0..6)
            .map(|k| {
                let y0 = -139.0 + 6.6 * f64::from(k);
                1.15 - segment(ax, y, [57.6, y0 + 2.6], [68.0, y0 - 0.8])
            })
            .fold(f64::MIN, f64::max)
    }

    /// Door cuts, the fuel flap and the bumper joints: lines pressed through the paint.
    fn cuts(x: f64, y: f64) -> f64 {
        let ax = x.abs();
        let door_front = segment(ax, y, [60.4, -41.0], [70.0, -46.5]);
        let door_rear = segment(ax, y, [59.6, 35.4], [71.0, 38.6]);
        let bumper_front = segment(ax, y, [70.5, -126.0], [77.0, -124.0]);
        let bumper_rear = segment(ax, y, [72.8, 123.0], [78.5, 122.0]);
        let flap = ((x + 62.5).hypot(y - 72.0) - 4.4).abs();
        let handle = segment(ax, y, [64.0, 20.0], [64.2, 29.0]) - 0.6;
        CUT - door_front
            .min(door_rear)
            .min(bumper_front)
            .min(bumper_rear)
            .min(flap)
            .min(handle)
    }

    /// Everything cut out of the painted body.
    fn openings(&self, x: f64, y: f64) -> f64 {
        let ax = x.abs();
        let panels = [
            &self.bonnet,
            &self.windscreen,
            &self.roof,
            &self.rear_screen,
            &self.boot,
            &self.door_glass,
            &self.quarter_glass,
            &self.headlamp,
            &self.tail_lamp,
        ];
        // The rear flares are bolted on: their joint runs a hand's breadth in from the edge.
        let joint = CUT - (self.outline.depth(x, y) - 9.0).abs();
        let joint = joint.min(y - 50.0).min(121.0 - y);
        let mut open = Self::slots(x, y).max(Self::cuts(x, y)).max(joint);
        for p in panels {
            open = open.max(p.depth(ax, y) + 2.0 * GAP);
        }
        // The scuttle between bonnet and glass is one black opening.
        let scuttle = (y - (cowl(ax) - 2.0)).min(cowl(ax) + 5.5 - y).min(56.5 - ax);
        open.max(scuttle)
    }

    /// Every part of the car, lamps unlit.
    #[must_use]
    pub fn panels() -> Vec<Panel> {
        let car = Arc::new(Self::new());
        let mut out = car.shell();
        out.extend(car.glazing());
        out.extend(car.lamps());
        out.extend(car.aero());
        out
    }

    /// Paint, bonnet, roof, boot lid and the black beneath them.
    fn shell(self: &Arc<Self>) -> Vec<Panel> {
        let b = self.outline.bounds(1.0);
        let c = Arc::clone(self);
        let c2 = Arc::clone(self);
        let c3 = Arc::clone(self);
        let under = Panel {
            name: "underlay",
            bounds: b,
            step: 1.2,
            floor: 0.0,
            finish: vec![Finish::Void],
            field: Box::new(move |x, y| c.outline.depth(x, y) - 0.6),
            height: Box::new(move |x, y, _| {
                let well = c2.vent.depth(x.abs(), y).max(Self::slots(x, y) - 0.4);
                c2.skin(x, y) - 3.0 - 5.0 * ease(-1.5, 1.0, well)
            }),
            slot: Slot::Plain,
        };
        let paint = Panel {
            name: "body",
            bounds: b,
            step: 0.3,
            floor: 2.0,
            finish: vec![Finish::Paint, Finish::Void],
            field: Box::new(move |x, y| c3.outline.depth(x, y).min(-c3.openings(x, y))),
            height: self.flush(),
            slot: Slot::Plain,
        };
        let c = Arc::clone(self);
        let bonnet = Panel {
            name: "bonnet",
            bounds: self.bonnet.bounds(1.0),
            step: 0.45,
            floor: 40.0,
            finish: vec![Finish::Forged, Finish::Void],
            field: Box::new(move |x, y| c.bonnet.depth(x, y).min(-(c.vent.depth(x.abs(), y) + GAP))),
            height: self.flush(),
            slot: Slot::Plain,
        };
        let mut out = vec![under, paint, bonnet, self.wiper()];
        for (name, side) in [("bolts_right", 1.0), ("bolts_left", -1.0)] {
            out.push(self.flare_bolts(name, side));
        }
        for (name, edge_of, top) in [("roof", &self.roof, Finish::Roof), ("boot", &self.boot, Finish::Forged)] {
            let l = edge_of.clone();
            out.push(Panel {
                name,
                bounds: l.bounds(1.0),
                step: 0.5,
                floor: 60.0,
                finish: vec![top, Finish::Void],
                field: Box::new(move |x, y| l.depth(x, y)),
                height: self.flush(),
                slot: Slot::Plain,
            });
        }
        for (name, side) in [("vent_right", 1.0), ("vent_left", -1.0)] {
            out.push(self.louvres(name, side));
        }
        for (name, x) in [("pin_right", 27.0), ("pin_left", -27.0)] {
            let c = Arc::clone(self);
            out.push(Panel {
                name,
                bounds: [x - 3.0, -158.0, x + 3.0, -152.0],
                step: 0.2,
                floor: 40.0,
                finish: vec![Finish::Alloy, Finish::Alloy],
                field: Box::new(move |px, py| 2.0 - (px - x).hypot(py + 155.0)),
                height: Box::new(move |px, py, d| c.skin(px, py) + 1.0 - edge(d, 0.8)),
                slot: Slot::Plain,
            });
        }
        out
    }

    /// One wiper, parked upright on the centre line as on a race car.
    fn wiper(self: &Arc<Self>) -> Panel {
        let c = Arc::clone(self);
        Panel {
            name: "wiper",
            bounds: [-4.0, -68.0, 8.0, -20.0],
            step: 0.2,
            floor: 60.0,
            finish: vec![Finish::Cage, Finish::Void],
            field: Box::new(|x, y| {
                let arm = 0.75 - segment(x, y, [4.4, -63.0], [2.6, -40.0]);
                let blade = 0.55 - segment(x, y, [1.0, -57.0], [1.6, -23.0]);
                let hub = 1.9 - (x - 4.4).hypot(y + 63.5);
                arm.max(blade).max(hub)
            }),
            height: Box::new(move |x, y, d| c.skin(x, y) + 1.6 - edge(d, 0.5)),
            slot: Slot::Plain,
        }
    }

    /// The bolts along a rear flare's joint.
    fn flare_bolts(self: &Arc<Self>, name: &'static str, side: f64) -> Panel {
        let heads: Vec<[f64; 2]> = (0..7)
            .filter_map(|k| {
                let y = 55.0 + 10.4 * f64::from(k);
                // Walk in from the edge to where the joint's outer side is 6.4 px deep.
                let x = (0..400)
                    .map(|i| 80.0 - 0.05 * f64::from(i))
                    .find(|&x| self.outline.depth(x, y) >= 6.4)?;
                Some([x * side, y])
            })
            .collect();
        let c = Arc::clone(self);
        let (a, b) = (side * 58.0, side * 76.0);
        Panel {
            name,
            bounds: [a.min(b), 52.0, a.max(b), 121.0],
            step: 0.18,
            floor: 50.0,
            finish: vec![Finish::Alloy, Finish::Alloy],
            field: Box::new(move |x, y| {
                0.85 - heads
                    .iter()
                    .map(|h| (x - h[0]).hypot(y - h[1]))
                    .fold(f64::MAX, f64::min)
            }),
            height: Box::new(move |x, y, d| c.skin(x, y) + 0.7 - edge(d, 0.6)),
            slot: Slot::Plain,
        }
    }

    /// The outer surface itself, up to the border.
    fn flush(self: &Arc<Self>) -> Height {
        let c = Arc::clone(self);
        Box::new(move |x, y, _| c.skin(x, y))
    }

    /// Four slanted blades in a bonnet vent, each diving under the next.
    fn louvres(self: &Arc<Self>, name: &'static str, side: f64) -> Panel {
        let l = if side > 0.0 {
            self.vent.clone()
        } else {
            self.vent.mirrored()
        };
        let c = Arc::clone(self);
        // Distance down the vent, along the car but square to its front edge.
        let along = move |x: f64, y: f64| (y + 140.0) + 0.32 * (x * side - 30.0);
        const PITCH: f64 = 7.4;
        const HALF: f64 = 0.36 * PITCH;
        // Leave an actual opening behind each blade. Put the wrap in the middle
        // of the gap so the height never jumps across one of the blade faces.
        let across = move |x: f64, y: f64| (along(x, y) - HALF + 0.5 * PITCH).rem_euclid(PITCH) - 0.5 * PITCH;
        Panel {
            name,
            bounds: l.bounds(1.0),
            step: 0.18,
            floor: 45.0,
            finish: vec![Finish::Satin, Finish::Void],
            field: Box::new(move |x, y| l.depth(x, y).min(HALF - across(x, y).abs())),
            height: Box::new(move |x, y, d| {
                let f = (across(x, y) + HALF) / PITCH;
                c.skin(x, y) - 0.7 - 5.6 * f - edge(d, 0.36)
            }),
            slot: Slot::Plain,
        }
    }

    /// Windscreen, side glass and rear screen. What shows behind the glass, the cage and the dash
    /// top, lies on it as parts of their own, so that it has clean borders.
    fn glazing(self: &Arc<Self>) -> Vec<Panel> {
        const FRONT_CAGE: [[[f64; 2]; 2]; 3] = [
            [[-48.0, -40.0], [-37.0, -8.0]],
            [[48.0, -40.0], [37.0, -8.0]],
            [[-40.0, -14.5], [40.0, -14.5]],
        ];
        const REAR_CAGE: [[[f64; 2]; 2]; 4] = [
            [[-36.0, 72.0], [30.0, 108.0]],
            [[36.0, 72.0], [-30.0, 108.0]],
            [[-42.0, 74.0], [-40.0, 104.0]],
            [[42.0, 74.0], [40.0, 104.0]],
        ];
        let glass = |name: &'static str, l: Loop| -> Panel {
            let c = Arc::clone(self);
            Panel {
                name,
                bounds: l.bounds(1.0),
                step: 0.4,
                floor: 55.0,
                finish: vec![Finish::Glass, Finish::Void],
                field: Box::new(move |x, y| l.depth(x, y)),
                height: Box::new(move |x, y, _| c.skin(x, y) - 0.35),
                slot: Slot::Plain,
            }
        };
        let behind = |name: &'static str, l: Loop, cage: &'static [[[f64; 2]; 2]], dash: bool| -> Panel {
            let c = Arc::clone(self);
            Panel {
                name,
                bounds: l.bounds(1.0),
                step: 0.3,
                floor: 55.0,
                finish: vec![Finish::Cage, Finish::Void],
                field: Box::new(move |x, y| {
                    let tubes = cage
                        .iter()
                        .map(|s| 1.35 - segment(x, y, s[0], s[1]))
                        .fold(f64::MIN, f64::max);
                    let top = if dash { cowl(x.abs()) + 12.0 - y } else { f64::MIN };
                    // The printed black border hides what lies behind the glass's edge.
                    tubes.max(top).min(l.depth(x, y) - 2.6)
                }),
                height: Box::new(move |x, y, _| c.skin(x, y) - 0.33),
                slot: Slot::Plain,
            }
        };
        vec![
            glass("windscreen", self.windscreen.clone()),
            behind("behind_windscreen", self.windscreen.clone(), &FRONT_CAGE, true),
            glass("rear_screen", self.rear_screen.clone()),
            behind("behind_rear_screen", self.rear_screen.clone(), &REAR_CAGE, false),
            glass("door_glass_right", self.door_glass.clone()),
            glass("door_glass_left", self.door_glass.mirrored()),
            glass("quarter_glass_right", self.quarter_glass.clone()),
            glass("quarter_glass_left", self.quarter_glass.mirrored()),
        ]
    }

    /// Headlamps and tail lamps: lenses flush with the skin over their works.
    fn lamps(self: &Arc<Self>) -> Vec<Panel> {
        let mut out = Vec::new();
        let projector = |x: f64, y: f64| {
            [[48.4, -158.2], [57.0, -151.8]]
                .iter()
                .map(|p| (x.abs() - p[0]).hypot(y - p[1]))
                .fold(f64::MAX, f64::min)
        };
        for (name, mirror) in [("headlamp_right", false), ("headlamp_left", true)] {
            let l = if mirror {
                self.headlamp.mirrored()
            } else {
                self.headlamp.clone()
            };
            let c = Arc::clone(self);
            let strip = curve(&[
                [41.0, -164.6],
                [51.4, -161.2],
                [60.2, -153.4],
                [66.2, -142.0],
                [68.6, -130.0],
            ]);
            out.push(Panel {
                name,
                bounds: l.bounds(1.0),
                step: 0.16,
                floor: 20.0,
                finish: vec![Finish::Glass, Finish::Daylight, Finish::Reflector, Finish::Void],
                field: Box::new(move |x, y| l.depth(x, y)),
                height: Box::new(move |x, y, d| {
                    // A shallow turned cup, its rounded chrome lip and the projector lens.
                    let r = projector(x, y);
                    let cup = 0.15 * bump(2.15, 0.98, r) - 0.30 * bump(0.0, 2.65, r) + 0.32 * bump(0.0, 1.35, r);
                    c.skin(x, y) - 0.2 + cup * ease(0.4, 1.0, d)
                }),
                slot: Slot::Insets(vec![
                    Box::new(move |x, y, d| (d - 0.8).min(0.75 - polyline(x.abs(), y, &strip))),
                    Box::new(move |x, y, d| {
                        let bowl = projector(x, y);
                        (d - 0.4).min(2.7 - bowl).min(bowl - 1.3)
                    }),
                ]),
            });
        }
        for (name, mirror) in [("tail_lamp_right", false), ("tail_lamp_left", true)] {
            let l = if mirror {
                self.tail_lamp.mirrored()
            } else {
                self.tail_lamp.clone()
            };
            let c = Arc::clone(self);
            // Two guides: a long one along the lens's outer edge and a short one inside it.
            let long = curve(&[[55.6, 159.6], [63.8, 151.8], [69.0, 139.0], [71.2, 126.6]]);
            let short = curve(&[[55.4, 155.0], [60.6, 150.2], [64.8, 143.0]]);
            out.push(Panel {
                name,
                bounds: l.bounds(1.0),
                step: 0.3,
                floor: 20.0,
                finish: vec![Finish::TailLens, Finish::TailLight, Finish::Void],
                field: Box::new(move |x, y| l.depth(x, y)),
                height: Box::new(move |x, y, _| c.skin(x, y) - 0.2),
                slot: Slot::Insets(vec![Box::new(move |x, y, d| {
                    let near = polyline(x.abs(), y, &long).min(polyline(x.abs(), y, &short) + 0.2);
                    (d - 0.6).min(0.85 - near)
                })]),
            });
        }
        out
    }

    /// Wing, stays, mirrors, splitter, skirts, diffuser and exhaust.
    fn aero(self: &Arc<Self>) -> Vec<Panel> {
        let mut out = vec![self.splitter(), Self::diffuser(), Self::wing(), Self::gurney()];
        for (names, side) in [
            (["skirt_right", "mirror_right", "end_plate_right", "stay_right"], 1.0),
            (["skirt_left", "mirror_left", "end_plate_left", "stay_left"], -1.0),
        ] {
            out.push(Self::skirt(names[0], side));
            out.push(Self::mirror(names[1], side));
            out.push(Self::end_plate(names[2], side));
            out.push(Self::stay(names[3], side));
        }
        // A pair each side. The limiter's two pops stand behind them.
        for (name, x) in [
            ("exhaust_left_outer", -37.5),
            ("exhaust_left_inner", -28.0),
            ("exhaust_right_inner", 28.0),
            ("exhaust_right_outer", 37.5),
        ] {
            out.push(Panel {
                name,
                bounds: [x - 4.5, 164.0, x + 4.5, 182.0],
                step: 0.3,
                floor: 10.0,
                finish: vec![Finish::Titanium, Finish::Void],
                field: Box::new(move |px, py| (3.9 - (px - x).abs()).min(py - 165.0).min(180.6 - py)),
                height: Box::new(move |px, _, _| 16.0 + (3.9f64 * 3.9 - (px - x).powi(2)).max(0.0).sqrt()),
                slot: Slot::Plain,
            });
        }
        out
    }

    /// The splitter: the nose's own line, a hand's breadth further out, back to the front wheels.
    fn splitter(self: &Arc<Self>) -> Panel {
        let c = Arc::clone(self);
        Panel {
            name: "splitter",
            bounds: [-84.0, -188.0, 84.0, -122.0],
            step: 0.6,
            floor: 5.0,
            finish: vec![Finish::Forged, Finish::Void],
            field: Box::new(move |x, y| {
                let out = 6.4 - 1.6 * ease(-160.0, -128.0, y);
                (c.outline.depth(x, y) + out).min(-124.5 - y)
            }),
            // The lip turns up a little at its edge: enough for a line of light on the flanks, too flat
            // for one round the whole nose.
            height: Box::new(|_, _, d| 9.0 + 0.8 * (1.0 - ease(0.8, 4.0, d)) - edge(d, 0.4)),
            slot: Slot::Plain,
        }
    }

    fn diffuser() -> Panel {
        let l = Loop::rounded(&[
            [-52.0, 158.0, 0.0],
            [52.0, 158.0, 0.0],
            [49.0, 178.4, 2.0],
            [-49.0, 178.4, 2.0],
        ]);
        Panel {
            name: "diffuser",
            bounds: l.bounds(1.0),
            step: 0.6,
            floor: 5.0,
            finish: vec![Finish::Satin, Finish::Void],
            field: Box::new(move |x, y| {
                let slot = (x / 12.0 - (x / 12.0).round()).abs() * 12.0;
                l.depth(x, y).min(slot - 0.5)
            }),
            height: Box::new(|_, _, d| 12.0 - edge(d, 0.8)),
            slot: Slot::Plain,
        }
    }

    fn skirt(name: &'static str, side: f64) -> Panel {
        let l = Loop::rounded(&[
            [58.0, -88.0, 0.0],
            [73.6, -88.0, 3.0],
            [75.4, -60.0, 0.0],
            [75.6, 0.0, 0.0],
            [76.0, 48.0, 0.0],
            [77.4, 68.0, 1.2],
            [58.0, 68.0, 0.0],
        ]);
        let l = if side > 0.0 { l } else { l.mirrored() };
        Panel {
            name,
            bounds: l.bounds(1.0),
            step: 0.6,
            floor: 5.0,
            finish: vec![Finish::Forged, Finish::Void],
            field: Box::new(move |x, y| l.depth(x, y)),
            height: Box::new(|_, _, d| 11.0 + 1.0 * (1.0 - ease(0.8, 4.6, d)) - edge(d, 0.4)),
            slot: Slot::Plain,
        }
    }

    fn mirror(name: &'static str, side: f64) -> Panel {
        let l = Loop::smooth(
            &[
                [60.0, -40.8],
                [66.0, -42.6],
                [71.6, -46.8],
                [78.4, -49.8],
                [84.4, -48.6],
                [87.0, -44.0],
                [85.4, -39.4],
                [79.4, -37.4],
                [72.0, -38.4],
                [66.0, -39.2],
                [60.0, -38.2],
            ],
            6,
        );
        let l = if side > 0.0 { l } else { l.mirrored() };
        Panel {
            name,
            bounds: l.bounds(1.0),
            step: 0.3,
            floor: 68.0,
            finish: vec![Finish::Forged, Finish::Void],
            field: Box::new(move |x, y| l.depth(x, y)),
            height: Box::new(|x, _, d| {
                let r = 2.0 + 3.6 * ease(64.0, 76.0, x.abs());
                79.0 + r - shoulder(d, r + 0.6)
            }),
            slot: Slot::Plain,
        }
    }

    /// The wing's leading and trailing edges at `ax` px from the centre line.
    fn wing_edges(ax: f64) -> [f64; 2] {
        [148.5 + 4.0 * (ax / 80.0).powi(2), 174.0 + 1.5 * (ax / 80.0).powi(2)]
    }

    fn wing_top(x: f64, y: f64) -> f64 {
        let [a, b] = Self::wing_edges(x.abs());
        let t = ((y - a) / (b - a)).clamp(0.0, 1.0);
        // A race wing works upside down: hollow on top, rising to its trailing edge.
        111.0 - 4.2 * (std::f64::consts::PI * t.powf(0.85)).sin() + 7.5 * t * t
    }

    fn wing() -> Panel {
        Panel {
            name: "wing",
            bounds: [-81.0, 147.0, 81.0, 177.0],
            step: 0.45,
            floor: 106.0,
            finish: vec![Finish::Forged, Finish::Void],
            field: Box::new(|x, y| {
                let [a, b] = Self::wing_edges(x.abs());
                (y - a).min(b - y).min(80.0 - x.abs())
            }),
            height: Box::new(|x, y, d| {
                let [a, _] = Self::wing_edges(x.abs());
                Self::wing_top(x, y) - shoulder((y - a).max(0.0), 3.4) - edge(d, 0.5)
            }),
            slot: Slot::Plain,
        }
    }

    fn gurney() -> Panel {
        Panel {
            name: "gurney",
            bounds: [-81.0, 172.0, 81.0, 178.0],
            step: 0.35,
            floor: 110.0,
            finish: vec![Finish::Satin, Finish::Void],
            field: Box::new(|x, y| {
                let b = Self::wing_edges(x.abs())[1];
                (y - (b - 0.9)).min(b + 0.7 - y).min(79.8 - x.abs())
            }),
            height: Box::new(|_, _, d| 117.6 - edge(d, 0.6)),
            slot: Slot::Plain,
        }
    }

    fn end_plate(name: &'static str, side: f64) -> Panel {
        Panel {
            name,
            bounds: [side * 81.2 - 3.0, 138.0, side * 81.2 + 3.0, 184.0],
            step: 0.3,
            floor: 96.0,
            finish: vec![Finish::Forged, Finish::Void],
            field: Box::new(move |x, y| {
                let half = 1.35 + 0.35 * ease(150.0, 178.0, y);
                (half - (x - side * 81.2).abs()).min(y - 140.0).min(182.0 - y)
            }),
            height: Box::new(|_, y, d| 113.0 + 9.0 * ease(140.0, 168.0, y) - edge(d, 1.1)),
            slot: Slot::Plain,
        }
    }

    /// A swan-neck stay: up from the boot, over the leading edge and down on the wing's top.
    fn stay(name: &'static str, side: f64) -> Panel {
        let x0 = side * 33.0;
        Panel {
            name,
            bounds: [x0 - 3.5, 124.0, x0 + 3.5, 166.0],
            step: 0.3,
            floor: 80.0,
            finish: vec![Finish::Alloy, Finish::Alloy],
            field: Box::new(move |x, y| {
                let foot = 1.0 * (1.0 - ease(126.0, 133.0, y));
                (1.45 + foot - (x - x0).abs()).min(y - 125.0).min(163.0 - y)
            }),
            height: Box::new(|_, y, d| {
                84.0 + 34.0 * ease(127.0, 148.0, y) - 1.2 * ease(150.0, 163.0, y) - edge(d, 0.7)
            }),
            slot: Slot::Plain,
        }
    }
}

/// A part that is no height field: a whole mesh of one finish.
pub struct Solid {
    /// Name, also the Blender object's.
    pub name: &'static str,
    /// What it is made of.
    pub finish: Finish,
    /// Its mesh.
    pub mesh: Cast,
}

/// The right front wheel on its steering axis, outer face towards +x: a semi-slick on a dished rim
/// with ten spokes, leaning by [`CAMBER`]. The left one is the same wheel turned half round.
#[must_use]
pub fn wheel() -> Vec<Solid> {
    let part = |name, finish, mesh| Solid { name, finish, mesh };
    let mut face = lathe(&[[DISH, 0.0], [DISH, RIM - 2.2]], 96, |_, _| 0.0);
    for i in 0..10 {
        spoke(&mut face, f64::from(i) * TAU / 10.0);
    }
    vec![
        part("tyre", Finish::Rubber, lathe(&tyre_section(), 480, tread)),
        part("rim_lip", Finish::Alloy, lathe(&FLANGE, 240, |_, _| 0.0)),
        part(
            "rim_barrel",
            Finish::Alloy,
            lathe(
                &[[DISH, RIM - 2.2], [9.7, RIM - 1.6], [10.35, RIM - 0.7]],
                240,
                |_, _| 0.0,
            ),
        ),
        part("rim_face", Finish::Satin, face),
        part(
            "hub",
            Finish::Alloy,
            lathe(&[[9.4, 0.0], [9.3, 1.9], [8.7, 2.7], [DISH, 3.4]], 48, |_, _| 0.0),
        ),
    ]
}

/// The rim's radius at its flange (18 inches), and where its face stands along the axle: the dish
/// is what is between it and the lip.
const RIM: f64 = 18.9;
const DISH: f64 = 5.6;
/// The rolled lip, as (along the axle, radius).
const FLANGE: [[f64; 2]; 7] = [
    [10.35, RIM - 0.7],
    [10.5, RIM - 0.45],
    [10.45, RIM - 0.15],
    [10.2, RIM + 0.05],
    [9.85, RIM + 0.1],
    [9.5, RIM - 0.05],
    [9.2, RIM - 0.5],
];

/// The tyre's section from its outer bead over the tread to the inner one.
fn tyre_section() -> Vec<[f64; 2]> {
    let [w, dia] = TYRE;
    let (hw, r) = (w * 0.5, dia * 0.5);
    // The side: out of the rim, round the bulge, over the shoulder.
    let along = Spline::new(&[
        [0.0, 8.9],
        [1.0, 10.05],
        [2.0, hw],
        [3.0, 10.3],
        [4.0, 9.55],
        [5.0, 8.4],
    ]);
    let out = Spline::new(&[
        [0.0, RIM - 0.4],
        [1.0, RIM + 0.8],
        [2.0, 21.7],
        [3.0, 23.6],
        [4.0, 24.75],
        [5.0, r - 0.27],
    ]);
    let side = (0..20).map(|i| f64::from(i) * 0.25).map(|t| [along.at(t), out.at(t)]);
    let crown = (-42..=42)
        .rev()
        .map(|i| f64::from(i) * 0.2)
        .map(|x| [x, r - 0.27 * (x / 8.4).powi(2)]);
    let mut section: Vec<[f64; 2]> = side.collect();
    let inner: Vec<[f64; 2]> = section.iter().rev().map(|[x, r]| [-x, *r]).collect();
    section.extend(crown);
    section.extend(inner);
    section
}

/// How deep the tread is cut at `x` along the axle and the angle `a` round it: two grooves round
/// the tyre, and sweeps from them out over the shoulders.
fn tread(x: f64, a: f64) -> f64 {
    let (r, u) = (TYRE[1] * 0.5, x.abs());
    let groove = (u - 3.3).abs() - 0.62;
    let pitch = TAU / 24.0;
    let at = (a + 0.034 * (u - 3.3)) / pitch;
    let sweep = (at - at.round()).abs() * pitch * r - 0.45;
    let sweep = if u > 4.2 && u < 9.9 { sweep } else { 1.0 };
    1.2 * (1.0 - ease(-0.25, 0.35, groove.min(sweep)))
}

/// A body turned about the axle: `section` as (along the axle, radius), ordered so that what is seen
/// lies on the right of its path, and `cut` how much comes off the radius there at an angle round it.
fn lathe(section: &[[f64; 2]], turns: u32, cut: impl Fn(f64, f64) -> f64) -> Cast {
    let mut out = Cast::default();
    for k in 0..turns {
        let a = f64::from(k) / f64::from(turns) * TAU;
        for &[x, r] in section {
            let r = r - cut(x, a);
            lean(&mut out.verts, [x, r * a.cos(), r * a.sin()]);
        }
    }
    let n = section.len() as u32;
    for k in 0..turns {
        for i in 0..n.saturating_sub(1) {
            let (a, b) = (k * n + i, (k + 1) % turns * n + i);
            out.faces.push(vec![a, b, b + 1, a + 1]);
            out.mats.push(0);
        }
    }
    out
}

/// Adds a spoke at the angle `a` to the rim's face: a bar that thins and falls towards the rim.
fn spoke(face: &mut Cast, a: f64) {
    let (sin, cos) = a.sin_cos();
    // (radius, half-width, front) at the hub and at the rim.
    let ends = [[2.6, 1.7, 8.5], [RIM - 2.0, 1.05, 7.6]];
    let at = |[r, half, _]: [f64; 3], side: f64, x: f64| {
        let v = half * side;
        [x, r * cos - v * sin, r * sin + v * cos]
    };
    let [hub, rim] = ends;
    let front = [
        at(hub, -1.0, hub[2]),
        at(hub, 1.0, hub[2]),
        at(rim, 1.0, rim[2]),
        at(rim, -1.0, rim[2]),
    ];
    let low = [
        at(hub, -1.0, hub[2]),
        at(rim, -1.0, rim[2]),
        at(rim, -1.0, DISH),
        at(hub, -1.0, DISH),
    ];
    let high = [
        at(hub, 1.0, DISH),
        at(rim, 1.0, DISH),
        at(rim, 1.0, rim[2]),
        at(hub, 1.0, hub[2]),
    ];
    for quad in [front, low, high] {
        let first = face.verts.len() as u32;
        for p in quad {
            lean(&mut face.verts, p);
        }
        face.faces.push((first..first + 4).collect());
        face.mats.push(0);
    }
}

/// Adds a point of the wheel, given round its axle, standing on the road and leaning by its camber.
fn lean(verts: &mut Vec<[f32; 3]>, [x, y, z]: [f64; 3]) {
    let (sin, cos) = CAMBER.to_radians().sin_cos();
    push(verts, x * cos - z * sin, y, x * sin + z * cos + TYRE[1] * 0.5);
}

/// A run of kerb seen from above, the road on its left, over three repeats of [`KERB`] centred on
/// the origin, so the middle repeat is lit and shadowed as if the kerb went on for ever.
///
/// The section is a race circuit's: flush with the road, up over ribs to a raised back edge.
#[must_use]
pub fn kerb() -> Panel {
    let [w, run] = KERB;
    let block = run / 4.0;
    // Eight ribs to a block, so a joint always falls in a valley.
    let pitch = block / 8.0;
    Panel {
        name: "kerb",
        bounds: [-1.0, -1.5 * run, w + 1.0, 1.5 * run],
        step: 0.4,
        floor: 0.0,
        finish: vec![Finish::KerbRed, Finish::KerbWhite, Finish::Void],
        field: Box::new(move |x, y| {
            let joint = ((y / block - (y / block).round()) * block).abs();
            x.min(w - x).min(joint - 0.35)
        }),
        height: Box::new(move |x, y, d| {
            let t = (x / w).clamp(0.0, 1.0);
            let rib = 0.5 - 0.5 * (std::f64::consts::TAU * y / pitch).cos();
            let amount = 1.9 * ease(0.05, 0.3, t) * (1.0 - 0.75 * ease(0.8, 0.98, t));
            1.6 + 6.0 * ease(0.0, 1.0, t) + amount * rib.powf(0.7) - edge(d, 0.8)
        }),
        slot: Slot::Cell(Box::new(move |_, y, _| {
            u8::from((y / block).floor().rem_euclid(2.0) > 0.5)
        })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spline_passes_its_knots_and_holds_its_ends() {
        let s = Spline::new(&[[0.0, 1.0], [2.0, 5.0], [3.0, 4.0], [7.0, 0.0]]);
        for (t, v) in [(0.0, 1.0), (2.0, 5.0), (3.0, 4.0), (7.0, 0.0), (-9.0, 1.0), (9.0, 0.0)] {
            assert!((s.at(t) - v).abs() < 1e-9, "{t}");
        }
    }

    #[test]
    fn the_body_is_the_footprint_the_cluster_draws() {
        let car = Car::new();
        let b = car.outline.bounds(0.0);
        let (len, wide) = ((b[3] - b[1]) / PX_PER_M, (b[2] - b[0]) / PX_PER_M);
        assert!((4.35..4.50).contains(&len), "{len} m long");
        assert!((1.88..1.96).contains(&wide), "{wide} m wide");
        assert!((b[0] + b[2]).abs() < 1e-6, "not symmetric");
    }

    #[test]
    fn the_skin_is_smooth_and_mirrored() {
        let car = Car::new();
        for iy in -170..165 {
            for ix in 0..60 {
                let (x, y) = (f64::from(ix), f64::from(iy));
                let z = car.skin(x, y);
                assert!(z.is_finite() && (15.0..108.0).contains(&z), "{z} at {x}, {y}");
                assert!((z - car.skin(-x, y)).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn panels_leave_a_gap_and_never_overlap() {
        let car = Car::new();
        let loops = [
            &car.bonnet,
            &car.windscreen,
            &car.roof,
            &car.rear_screen,
            &car.boot,
            &car.door_glass,
            &car.quarter_glass,
            &car.headlamp,
            &car.tail_lamp,
        ];
        for iy in -360..350 {
            for ix in 0..156 {
                let (x, y) = (f64::from(ix) * 0.5, f64::from(iy) * 0.5);
                // Between two panels their distances add up to minus the gap.
                let mut d: Vec<f64> = loops.iter().map(|l| l.depth(x, y)).collect();
                d.sort_by(|a, b| b.total_cmp(a));
                assert!(d[0] + d[1] < -2.0 * GAP, "two panels meet at {x}, {y}");
            }
        }
    }

    #[test]
    fn a_cast_closes_its_border_with_walls_and_indexes_every_vertex() {
        let m = kerb().cast();
        assert_eq!(m.faces.len(), m.mats.len());
        assert!(m.faces.iter().flatten().all(|&i| (i as usize) < m.verts.len()));
        assert!((0..3).all(|s| m.mats.contains(&s)));
        assert!(m.verts.iter().flatten().all(|v| v.is_finite()));
    }

    #[test]
    fn the_bonnet_vents_are_open_between_blades_on_both_sides() {
        let car = Arc::new(Car::new());
        for side in [-1.0, 1.0] {
            let p = car.louvres("vent", side);
            let x = side * 35.0;
            for i in 0..4 {
                let y = -140.0 - 0.32 * 5.0 + f64::from(i) * 7.4;
                assert!(p.inside(x, y + 2.5) > 0.0);
                assert!(p.inside(x, y + 6.4) < 0.0);
            }
            let mesh = p.cast();
            for (f, m) in mesh.faces.iter().zip(&mesh.mats) {
                if *m != 0 {
                    continue;
                }
                let heights = f.iter().map(|i| mesh.verts[*i as usize][2]);
                let span = heights.clone().fold(f32::MIN, f32::max) - heights.fold(f32::MAX, f32::min);
                assert!(span < 1.1, "a face bridges the opening ({span})");
            }
        }
    }

    #[test]
    fn the_lens_inlays_follow_their_curves_without_separating_the_glass() {
        for p in Arc::new(Car::new()).lamps() {
            let mesh = p.cast();
            let mut edges = HashMap::new();
            let mut seam = 0;
            let mut diagonal = 0;
            let wall = (p.finish.len() - 1) as u8;
            for (face, &m) in mesh.faces.iter().zip(&mesh.mats) {
                if m == wall {
                    continue;
                }
                assert!(face.len() >= 3);
                for (&a, &b) in face.iter().zip(face.iter().cycle().skip(1)) {
                    assert_ne!(a, b);
                    if let Some((other, from)) = edges.remove(&(a.min(b), a.max(b))) {
                        assert_eq!(from, b);
                        if m == other {
                            continue;
                        }
                        seam += 1;
                        let ([x, y, _], [u, v, _]) = (mesh.verts[a as usize], mesh.verts[b as usize]);
                        if x != u && y != v {
                            diagonal += 1;
                        }
                    } else {
                        edges.insert((a.min(b), a.max(b)), (m, a));
                    }
                }
            }
            // All the unpaired edges must lie on the outer lens, never inside a guide.
            assert!(edges.values().all(|&(m, _)| m == 0), "{}: split seam", p.name);
            assert!(seam > 100 && diagonal * 10 > seam * 9, "{}: {diagonal}/{seam}", p.name);
            for slot in 0..=wall {
                assert!(mesh.mats.contains(&slot));
            }
        }
    }

    #[test]
    fn the_wheel_is_whole_and_its_rim_shows_past_the_arch() {
        let parts = wheel();
        for p in &parts {
            assert!(!p.mesh.faces.is_empty(), "{}", p.name);
            assert_eq!(p.mesh.faces.len(), p.mesh.mats.len(), "{}", p.name);
            let n = p.mesh.verts.len();
            assert!(p.mesh.faces.iter().flatten().all(|&i| (i as usize) < n), "{}", p.name);
            assert!(p.mesh.verts.iter().flatten().all(|v| v.is_finite()), "{}", p.name);
        }
        let verts = || parts.iter().flat_map(|p| p.mesh.verts.iter());
        // It stands on the road, and it is as long as the tyre is high.
        assert!(verts().map(|v| v[2]).fold(f32::MAX, f32::min).abs() < 1.0);
        let long = verts().map(|v| f64::from(v[1])).fold(0.0, f64::max);
        assert!((long - TYRE[1] * 0.5).abs() < 0.1, "{long}");
        // Straight ahead, the outer face stands proud of the body, so there is always some rim to see.
        let [x, y] = FRONT_WHEEL;
        let out = verts().map(|v| f64::from(v[0])).fold(0.0, f64::max) + x;
        assert!(Car::panels().iter().all(|p| p.inside(out - 2.0, y) <= 0.0), "{out}");
    }

    #[test]
    fn the_kerb_repeats() {
        let k = kerb();
        for iy in -100..100 {
            for ix in 1..44 {
                let (x, y) = (f64::from(ix), f64::from(iy) + 0.3);
                let d = k.inside(x, y);
                assert!((d - k.inside(x, y + KERB[1])).abs() < 1e-6 || iy as f64 + 0.3 + KERB[1] > 1.5 * KERB[1]);
                if d > 0.0 {
                    assert_eq!(k.finish_at(x, y, d), k.finish_at(x, y - KERB[1] / 2.0, d));
                    assert!((k.top(x, y, d) - k.top(x, y - KERB[1] / 2.0, d)).abs() < 1e-6);
                }
            }
        }
    }
}
