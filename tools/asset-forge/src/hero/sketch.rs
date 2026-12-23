//! A scene's look in seconds, with no Blender and no card: every face of its parts mirrors the rig's
//! lamps, and the key throws its shadow. It settles shape, heights, layout and the balance of the light
//! before a job queues for the card. It knows no grain, no light that bounces from part to part and no
//! clear glass, and lines under half a pixel come out dotted, so the render stays the judge.
//!
//! `asset-forge --sketch <folder> <the usual command>` draws the first scene that would be rendered into
//! `<folder>/<scene>.png`, at 1:1 and finished as a plate is, and stops there. Scenes that are up to date
//! are passed as usual. Nothing is written to the recipe's own folder.
use super::frame::{View, PX};
use super::geom::{Mesh, Outline, Profile};
use super::mat::Mat;
use super::part::{Part, Seen, Shape};
use super::rig::Rig;
use super::ship::{self, FILM_KNEE};
use super::{gate, Scene};
use crate::error::{io_err, tool_err, ForgeError, Result};
use crate::img::{self, Img};
use serde_json::Value;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::path::Path;
use std::time::Instant;

/// A point or a direction in local px: x right, y down, z towards the camera.
type V3 = [f32; 3];

fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(a: V3) -> V3 {
    let l = dot(a, a).sqrt().max(1e-12);
    a.map(|v| v / l)
}

/// `a` and `k` times `b`.
fn along(a: V3, b: V3, k: f32) -> V3 {
    [a[0] + k * b[0], a[1] + k * b[1], a[2] + k * b[2]]
}

/// How a surface takes the light.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Metal,
    Paint,
    Lamp,
}

/// A material as the sketch knows it, on the part that wears it.
#[derive(Debug, Clone, PartialEq)]
struct Surface {
    kind: Kind,
    colour: V3,
    glow: V3,
    rough: f32,
    /// Share of the anisotropy, and whether the light runs across the grooves.
    grooves: f32,
    across: bool,
    finish: String,
    coat: f32,
    coat_rough: f32,
    /// Blender's specular level: 0.5 is a plain clear surface, 0 one without gloss.
    level: f32,
    at: [f32; 2],
    turn: f32,
}

impl Surface {
    fn of(m: &Mat, part: &Part) -> Self {
        let num = |k: &str, or: f32| m.v.get(k).and_then(Value::as_f64).map_or(or, |v| v as f32);
        let rgb = |k: &str, or: V3| match m.v.get(k).and_then(Value::as_array) {
            Some(a) if a.len() >= 3 => [0, 1, 2].map(|i| a[i].as_f64().unwrap_or(0.0) as f32),
            _ => or,
        };
        let text = |k: &str| m.v.get(k).and_then(Value::as_str).unwrap_or_default();
        let kind = match text("kind") {
            "metal" | "guilloche" => Kind::Metal,
            "emission" | "led" => Kind::Lamp,
            _ => Kind::Paint,
        };
        let colour = rgb("color", [0.3; 3]);
        let power = num("emit_strength", if kind == Kind::Lamp { 1.0 } else { 0.0 });
        Self {
            kind,
            colour,
            glow: rgb("emit", colour).map(|c| c * power),
            rough: num("rough", 0.3),
            grooves: num("aniso", 0.0),
            across: m.v.get("across").and_then(Value::as_bool).unwrap_or(false),
            finish: text("finish").into(),
            coat: num("coat", if text("kind") == "jewel" { 1.0 } else { 0.0 }),
            coat_rough: num("coat_rough", 0.03),
            level: num("spec", 0.5),
            at: part.at,
            turn: part.rot.to_radians(),
        }
    }

    /// The direction in the face in which the grooves spread the light, and how rough it is along and
    /// across it. `None` for a finish without grooves.
    fn spread(&self, x: f32, y: f32) -> Option<([f32; 2], f32)> {
        if self.grooves <= 0.0 {
            return None;
        }
        let from = [x - self.at[0], y - self.at[1]];
        let l = from[0].hypot(from[1]).max(1e-3);
        let out = [from[0] / l, from[1] / l];
        let groove = match self.finish.as_str() {
            "spun" => [-out[1], out[0]],
            "sunray" => out,
            "linear" => [self.turn.cos(), self.turn.sin()],
            _ => return None,
        };
        let wide = if self.across { [-groove[1], groove[0]] } else { groove };
        Some((wide, (1.0 - 0.9 * self.grooves.min(1.0)).sqrt()))
    }
}

/// What the camera sees at each pixel: the height, the normal and the surface of the highest face.
struct Canvas {
    w: usize,
    h: usize,
    /// Output px per local px, and the local point at the upper left corner.
    k: f32,
    from: [f32; 2],
    z: Vec<f32>,
    n: Vec<V3>,
    /// Surface number from 1; 0 where there is nothing.
    s: Vec<u32>,
}

impl Canvas {
    fn new(w: usize, h: usize, k: f32, from: [f32; 2]) -> Self {
        Self {
            w,
            h,
            k,
            from,
            z: vec![f32::NEG_INFINITY; w * h],
            n: vec![[0.0, 0.0, 1.0]; w * h],
            s: vec![0; w * h],
        }
    }

    /// The pixel centres between two edges along one axis.
    fn span(a: f32, b: f32, n: usize) -> std::ops::Range<usize> {
        let clip = |v: f32| (v - 0.5).ceil().clamp(0.0, n as f32) as usize;
        clip(a)..clip(b).max(clip(a))
    }

    fn put(&mut self, i: usize, z: f32, n: V3, s: u32) {
        if z > self.z[i] {
            (self.z[i], self.s[i]) = (z, s);
            // Seen from above, whichever way the face was wound.
            self.n[i] = if n[2] < 0.0 { n.map(|v| -v) } else { n };
        }
    }

    /// A triangle with a normal at each corner.
    fn triangle(&mut self, p: [V3; 3], n: [V3; 3], s: u32) {
        let [a, b, c] = p.map(|v| [(v[0] - self.from[0]) * self.k, (v[1] - self.from[1]) * self.k]);
        let side =
            |a: [f32; 2], b: [f32; 2], q: [f32; 2]| (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]);
        let area = side(a, b, c);
        if area.abs() < 1e-7 {
            return;
        }
        let of = |i: usize| {
            let (u, v, w) = (a[i], b[i], c[i]);
            (u.min(v).min(w) - 1e-3, u.max(v).max(w) + 1e-3)
        };
        let ((x0, x1), (y0, y1)) = (of(0), of(1));
        for y in Self::span(y0, y1, self.h) {
            for x in Self::span(x0, x1, self.w) {
                let q = [x as f32 + 0.5, y as f32 + 0.5];
                let t = [side(b, c, q) / area, side(c, a, q) / area, side(a, b, q) / area];
                if t.iter().any(|v| *v < -1e-3) {
                    continue;
                }
                let mix = |i: usize| t[0] * n[0][i] + t[1] * n[1][i] + t[2] * n[2][i];
                let z = t[0] * p[0][2] + t[1] * p[1][2] + t[2] * p[2][2];
                self.put(y * self.w + x, z, unit([mix(0), mix(1), mix(2)]), s);
            }
        }
    }

    /// A flat polygon of any shape.
    fn polygon(&mut self, p: &[V3], s: u32) {
        let n = facing(p.iter().copied());
        let (Some(first), true) = (p.first().copied(), n[2].abs() > 0.01) else {
            return;
        };
        let (lo, hi) = p
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v[1]), b.max(v[1])));
        let row = |y: f32| (y - self.from[1]) * self.k;
        let mut cuts = Vec::new();
        for y in Self::span(row(lo), row(hi), self.h) {
            let at = (y as f32 + 0.5) / self.k + self.from[1];
            cuts.clear();
            for (i, a) in p.iter().enumerate() {
                let b = p[(i + 1) % p.len()];
                if (a[1] <= at) != (b[1] <= at) {
                    cuts.push(a[0] + (at - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                }
            }
            cuts.sort_by(f32::total_cmp);
            for pair in cuts.chunks_exact(2) {
                let [x0, x1] = [pair[0], pair[1]].map(|x| (x - self.from[0]) * self.k);
                for x in Self::span(x0, x1, self.w) {
                    let px = (x as f32 + 0.5) / self.k + self.from[0];
                    let z = first[2] - (n[0] * (px - first[0]) + n[1] * (at - first[1])) / n[2];
                    self.put(y * self.w + x, z, n, s);
                }
            }
        }
    }

    /// One part, its first material being surface `first`.
    fn part(&mut self, part: &Part, first: u32) {
        let (s, c) = part.rot.to_radians().sin_cos();
        // Clockwise on the screen, where y runs down.
        let turn = |v: V3| [v[0] * c - v[1] * s, v[0] * s + v[1] * c, v[2]];
        let place = |v: V3| {
            let t = turn(v);
            [t[0] + part.at[0], t[1] + part.at[1], t[2] + part.z]
        };
        let slot = |m: u8| first + u32::from(m).min(part.mats.len().saturating_sub(1) as u32);
        match &part.shape {
            Shape::Mesh(m) => self.mesh(m, place, slot),
            Shape::Lathe(p) => self.lathe(p, place, turn, slot),
            Shape::Extrude { outline, thick, bevel } => self.extrude(outline, *thick, *bevel, place, turn, slot(0)),
        }
    }

    fn mesh(&mut self, m: &Mesh, place: impl Fn(V3) -> V3, slot: impl Fn(u8) -> u32) {
        let v: Vec<V3> = m.verts.iter().map(|p| place(*p)).collect();
        let flat: Vec<V3> = m
            .faces
            .iter()
            .map(|f| facing(f.iter().map(|i| v[*i as usize])))
            .collect();
        // Which faces meet at each corner, so that a smooth mesh turns without facets.
        let mut start = vec![0usize; v.len() + 1];
        for i in m.faces.iter().flatten() {
            start[*i as usize + 1] += 1;
        }
        for i in 1..start.len() {
            start[i] += start[i - 1];
        }
        let (mut next, mut of) = (start.clone(), vec![0usize; start[v.len()]]);
        for (k, f) in m.faces.iter().enumerate() {
            for i in f {
                of[next[*i as usize]] = k;
                next[*i as usize] += 1;
            }
        }
        for (k, f) in m.faces.iter().enumerate() {
            let s = slot(m.mats.get(k).copied().unwrap_or(0));
            let own = flat[k];
            if f.len() > 4 {
                let p: Vec<V3> = f.iter().map(|i| v[*i as usize]).collect();
                self.polygon(&p, s);
                continue;
            }
            let corner = |i: u32| {
                let near = &of[start[i as usize]..start[i as usize + 1]];
                let close = near
                    .iter()
                    .map(|g| flat[*g])
                    .filter(|n| m.smooth && dot(*n, own) > 0.82);
                unit(close.fold(own, |a, n| along(a, n, 1.0)))
            };
            for j in 2..f.len() {
                let t = [f[0], f[j - 1], f[j]];
                self.triangle(t.map(|i| v[i as usize]), t.map(corner), s);
            }
        }
    }

    fn lathe(&mut self, p: &Profile, place: impl Fn(V3) -> V3, turn: impl Fn(V3) -> V3, slot: impl Fn(u8) -> u32) {
        let bands: Vec<[f32; 2]> = p
            .points
            .windows(2)
            .map(|w| {
                let (r, z) = (w[1].r - w[0].r, w[1].z - w[0].z);
                let l = r.hypot(z).max(1e-9);
                [-z / l, r / l]
            })
            .collect();
        // A band's normal at one of its ends: shared with the next band unless a crisp edge runs there.
        let end = |i: usize, other: Option<usize>, sharp: bool| {
            let own = bands[i];
            match other.and_then(|k| bands.get(k)) {
                Some(n) if !sharp && n[0] * own[0] + n[1] * own[1] > 0.5 => [own[0] + n[0], own[1] + n[1]],
                _ => own,
            }
        };
        for (i, w) in p.points.windows(2).enumerate() {
            let around = (TAU * w[0].r.max(w[1].r) * self.k / 3.0).ceil().clamp(48.0, 1500.0) as usize;
            let n = [end(i, i.checked_sub(1), w[0].sharp), end(i, Some(i + 1), w[1].sharp)];
            let at = |j: usize, a: f32| {
                let (s, c) = a.sin_cos();
                let (r, m) = (w[j].r, n[j]);
                (place([r * c, r * s, w[j].z]), unit(turn([m[0] * c, m[0] * s, m[1]])))
            };
            for k in 0..around {
                let (a, b) = (TAU * k as f32 / around as f32, TAU * (k + 1) as f32 / around as f32);
                let q = [at(0, a), at(1, a), at(1, b), at(0, b)];
                for t in [[0, 1, 2], [0, 2, 3]] {
                    self.triangle(t.map(|i| q[i].0), t.map(|i| q[i].1), slot(w[0].mat));
                }
            }
        }
    }

    fn extrude(
        &mut self,
        outline: &Outline,
        thick: f32,
        bevel: f32,
        place: impl Fn(V3) -> V3,
        turn: impl Fn(V3) -> V3,
        s: u32,
    ) {
        let o = &outline.points;
        let n = o.len();
        if n < 3 {
            return;
        }
        let area: f32 = (0..n)
            .map(|i| o[i][0] * o[(i + 1) % n][1] - o[(i + 1) % n][0] * o[i][1])
            .sum();
        let inward = |a: [f32; 2], b: [f32; 2]| {
            let (x, y) = (b[0] - a[0], b[1] - a[1]);
            let l = x.hypot(y).max(1e-9) * area.signum();
            [-y / l, x / l]
        };
        // How far each corner moves for one px of inset.
        let miter: Vec<[f32; 2]> = (0..n)
            .map(|i| {
                let (a, b) = (inward(o[(i + n - 1) % n], o[i]), inward(o[i], o[(i + 1) % n]));
                let k = 1.0 / (1.0 + a[0] * b[0] + a[1] * b[1]).max(0.35);
                [(a[0] + b[0]) * k, (a[1] + b[1]) * k]
            })
            .collect();
        let round = |j: usize| (FRAC_PI_2 * j as f32 / 6.0).sin_cos();
        let at = |i: usize, j: usize| {
            let (sin, cos) = round(j);
            let (d, m) = (bevel * (1.0 - cos), miter[i % n]);
            let p = o[i % n];
            let up = unit([-m[0], -m[1], 0.0]).map(|v| v * cos);
            (
                place([p[0] + m[0] * d, p[1] + m[1] * d, thick - bevel + bevel * sin]),
                unit(turn([up[0], up[1], sin])),
            )
        };
        if bevel > 0.0 {
            for i in 0..n {
                for j in 0..6 {
                    let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                    for t in [[0, 1, 2], [0, 2, 3]] {
                        self.triangle(t.map(|k| q[k].0), t.map(|k| q[k].1), s);
                    }
                }
            }
        }
        let top: Vec<V3> = (0..n).map(|i| at(i, 6).0).collect();
        self.polygon(&top, s);
    }
}

/// The normal of a polygon, or straight up for one without an area.
fn facing(p: impl Iterator<Item = V3> + Clone) -> V3 {
    let mut n = [0.0f32; 3];
    for (a, b) in p.clone().zip(p.clone().cycle().skip(1)) {
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    if dot(n, n) < 1e-14 {
        [0.0, 0.0, 1.0]
    } else {
        unit(n)
    }
}

/// Side of a light table, and how far from straight up it reaches.
const TABLE: usize = 144;
const REACH: f32 = 0.75 * PI;
/// Mean brightness of the studio picture round the rig, for a strength of 1.
const STUDIO: f32 = 0.35;

/// The light that comes back from every direction, for one roughness.
struct Table(Vec<V3>);

impl Table {
    fn of(light: impl Fn(V3) -> V3 + Sync) -> Self {
        let rows = |y: usize| {
            let light = &light;
            (0..TABLE).map(move |x| {
                let [u, v] = [x, y].map(|i| (i as f32 + 0.5) / TABLE as f32 * 2.0 - 1.0);
                let ((s, c), l) = ((u.hypot(v).min(1.0) * REACH).sin_cos(), u.hypot(v).max(1e-6));
                light([s * u / l, s * v / l, c])
            })
        };
        Self(in_parts(TABLE, |y| rows(y).collect::<Vec<V3>>()).concat())
    }

    fn towards(&self, d: V3) -> V3 {
        let (l, t) = (d[0].hypot(d[1]).max(1e-9), d[2].clamp(-1.0, 1.0).acos() / REACH);
        let at = |v: f32| (((v / l * t + 1.0) * 0.5 * TABLE as f32) - 0.5).clamp(0.0, TABLE as f32 - 1.001);
        let (x, y) = (at(d[0]), at(d[1]));
        let (i, j, fx, fy) = (x as usize, y as usize, x.fract(), y.fract());
        let get = |i: usize, j: usize| self.0[j * TABLE + i];
        let (a, b, c, e) = (get(i, j), get(i + 1, j), get(i, j + 1), get(i + 1, j + 1));
        [0, 1, 2].map(|k| {
            let (top, foot) = (a[k] + (b[k] - a[k]) * fx, c[k] + (e[k] - c[k]) * fx);
            top + (foot - top) * fy
        })
    }
}

/// `make` for every row of `n`, on four threads.
fn in_parts<T: Send>(n: usize, make: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let per = n.div_ceil(4).max(1);
    let make = &make;
    std::thread::scope(|s| {
        let parts: Vec<_> = (0..n.div_ceil(per))
            .map(|p| s.spawn(move || (p * per..((p + 1) * per).min(n)).map(make).collect::<Vec<T>>()))
            .collect();
        // A thread can only end early by a panic, and then its rows are missing from the picture.
        parts.into_iter().filter_map(|p| p.join().ok()).flatten().collect()
    })
}

/// The rig's lamps as points: the direction of each from the middle of the scene, and its light.
struct Room {
    points: Vec<(V3, V3)>,
    /// The first of them are the key's.
    key: usize,
    /// How far away the lamps stand on average (local px).
    far: f32,
    sky: f32,
}

impl Room {
    /// `fine`: points along each side of a lamp.
    fn new(rig: &Rig, fine: usize) -> Self {
        let mut lamps: Vec<_> = rig.lights.iter().collect();
        lamps.sort_by_key(|l| l.name != "key");
        let (mut points, mut key, mut far) = (Vec::new(), 0, 0.0);
        for (i, l) in lamps.iter().enumerate() {
            let (p, energy) = l.place();
            let mid = [p[0], -p[1], p[2]].map(|v| v / PX);
            let (dist, aim) = (dot(mid, mid).sqrt(), unit(mid));
            far += dist / lamps.len() as f32;
            // Its long side lies level.
            let level = if aim[2].abs() > 0.999 {
                [1.0, 0.0, 0.0]
            } else {
                unit([-aim[1], aim[0], 0.0])
            };
            let upright = [
                aim[1] * level[2] - aim[2] * level[1],
                aim[2] * level[0] - aim[0] * level[2],
                aim[0] * level[1] - aim[1] * level[0],
            ];
            let ny = if l.strip { 3 } else { fine };
            for k in 0..fine * ny {
                let [u, v] = [(k % fine, fine), (k / fine, ny)].map(|(i, n)| (i as f32 + 0.5) / n as f32 - 0.5);
                let q = along(along(mid, level, u * l.size[0]), upright, v * l.size[1]);
                let r2 = dot(q, q);
                let d = unit(q);
                // Radiance times solid angle, the lamp's area cancelled out.
                let e = energy / (PI * (fine * ny) as f32) * dot(d, aim).max(0.0) / (r2 * PX * PX);
                points.push((d, l.color.map(|c| c * e)));
            }
            if i == 0 {
                key = points.len();
            }
        }
        Self {
            points,
            key,
            far: far.max(1.0),
            sky: rig.hdri * STUDIO,
        }
    }

    /// What a metal of this roughness mirrors, from the key alone or from everything.
    fn mirrored(&self, rough: f32, key: bool) -> Table {
        let a2 = (rough * rough).max(0.012).powi(2);
        let (points, sky) = if key {
            (&self.points[..self.key], 0.0)
        } else {
            (&self.points[..], self.sky)
        };
        Table::of(|r| {
            points.iter().fold([sky; 3], |sum, (d, light)| {
                let half = 0.5 * (1.0 + dot(r, *d).clamp(-1.0, 1.0));
                let t = half * (a2 - 1.0) + 1.0;
                along(sum, *light, a2 / (4.0 * PI * t * t))
            })
        })
    }

    /// What lies on a matt face, for each way it can face.
    fn lying(&self) -> Table {
        Table::of(|n| {
            self.points.iter().fold([self.sky; 3], |sum, (d, light)| {
                along(sum, *light, dot(n, *d).max(0.0) / PI)
            })
        })
    }
}

/// Where the shares of a lobe lie, in units of its roughness: nine equal parts of the slopes that a
/// brushed metal's grooves have across them.
fn shares() -> [f32; 9] {
    std::array::from_fn(|i| {
        let u = (i as f32 + 0.5) / 9.0;
        (2.0 * u - 1.0) / (2.0 * (u * (1.0 - u)).sqrt())
    })
}

/// The share of light a clear surface throws back when it is seen at an angle whose cosine is `c`: 4 % square
/// on at a specular level of 0.5, twice that at 60 degrees, and nearly all of it at a grazing angle.
fn fresnel(level: f32, c: f32) -> f32 {
    let root = (0.08 * level.clamp(0.0, 1.0)).sqrt();
    let ior = (1.0 + root) / (1.0 - root);
    let c = c.clamp(1e-3, 1.0);
    let g = (ior * ior - 1.0 + c * c).sqrt();
    let (across, along) = ((g - c) / (g + c), (c * (g + c) - 1.0) / (c * (g - c) + 1.0));
    0.5 * across * across * (1.0 + along * along)
}

/// The scene as its camera would see it, straight sRGB with alpha at the frame's own resolution, like the
/// first picture of [`Scene::render`].
pub fn draw(scene: &Scene) -> Result<Img> {
    if scene.frame.view != View::Ortho {
        return Err(tool_err("sketch", "only for a camera that looks straight down"));
    }
    super::sound(&scene.name, &scene.to_json(Path::new("")))?;
    let (w, h) = scene.frame.resolution();
    let (w, h) = (w as usize, h as usize);
    let k = scene.frame.scale;
    let mut c = Canvas::new(w, h, k, [scene.frame.x, scene.frame.y]);
    let mut worn: Vec<(Surface, bool)> = Vec::new();
    for part in scene.parts.iter().filter(|p| matches!(p.seen, Seen::Yes | Seen::Hole)) {
        // Clear glass would hide what lies under it.
        if part
            .mats
            .iter()
            .any(|m| m.v.get("kind").and_then(Value::as_str) == Some("glass"))
        {
            continue;
        }
        c.part(part, worn.len() as u32 + 1);
        worn.extend(
            part.mats
                .iter()
                .map(|m| (Surface::of(m, part), part.seen == Seen::Hole)),
        );
    }

    // One pair of light tables for each roughness in the scene.
    let grain = |rough: f32| (rough.clamp(0.0, 1.0) * 50.0).round() as usize;
    let mut tables: Vec<Option<[Table; 2]>> = (0..=50).map(|_| None).collect();
    let (coarse, fine) = (Room::new(&scene.rig, 10), Room::new(&scene.rig, 26));
    let narrow = |s: &Surface| {
        s.spread(1.0, 0.0)
            .map_or(s.rough, |(_, stretch)| s.rough * stretch.sqrt())
    };
    for s in worn.iter().flat_map(|(s, _)| [narrow(s), s.coat_rough]) {
        let slot = &mut tables[grain(s)];
        if slot.is_none() {
            let room = if s < 0.28 { &fine } else { &coarse };
            *slot = Some([room.mirrored(s, false), room.mirrored(s, true)]);
        }
    }
    let lying = coarse.lying();
    let shares = shares();
    let light = 2f32.powf(scene.rig.exposure);

    // Towards the key: px along the picture for one px up.
    let key = coarse.points[..coarse.key]
        .iter()
        .fold([0.0; 3], |a, (d, _)| along(a, *d, 1.0));
    let flat = key[0].hypot(key[1]).max(1e-6);
    let (step, climb) = ([key[0] / flat, key[1] / flat], key[2] / flat / k);
    let shaded = |x: usize, y: usize, z: f32| {
        let deepest = (1..=(36.0 * k) as usize).fold(0.0f32, |most, s| {
            let (u, v) = (x as f32 + step[0] * s as f32, y as f32 + step[1] * s as f32);
            if u < 0.0 || v < 0.0 || u >= w as f32 || v >= h as f32 {
                return most;
            }
            most.max(c.z[v as usize * w + u as usize] - z - climb * s as f32)
        });
        (deepest / 1.2).clamp(0.0, 1.0)
    };
    let pixel = |x: usize, y: usize| -> [f32; 4] {
        let i = y * w + x;
        let Some((s, hole)) = (c.s[i] as usize).checked_sub(1).and_then(|s| worn.get(s)) else {
            return [0.0; 4];
        };
        if *hole {
            return [0.0; 4];
        }
        let at = [(x as f32 + 0.5) / k + c.from[0], (y as f32 + 0.5) / k + c.from[1]];
        let n = c.n[i];
        let to_eye = scene
            .eye
            .map_or([0.0, 0.0, 1.0], |[ex, ey, d]| unit([ex - at[0], ey - at[1], d]));
        let shade = shaded(x, y, c.z[i]);
        // A lamp stands a little to the side for a face off the middle.
        let off = [at[0] - scene.rig.target[0], at[1] - scene.rig.target[1]].map(|v| v / coarse.far);
        let seen = |rough: f32, n: V3| {
            let r = along(to_eye.map(|v| -v), n, 2.0 * dot(n, to_eye));
            let r = unit([r[0] + off[0], r[1] + off[1], r[2]]);
            tables[grain(rough)]
                .as_ref()
                .map_or([0.0; 3], |[all, key]| along(all.towards(r), key.towards(r), -shade))
        };
        let gloss = match s.spread(at[0], at[1]) {
            None => seen(s.rough, n),
            Some((wide, stretch)) => {
                let reach = s.rough * s.rough / stretch;
                shares.iter().fold([0.0; 3], |sum, q| {
                    let tilt = [wide[0] * reach * q, wide[1] * reach * q, 0.0];
                    along(sum, seen(narrow(s), unit(along(n, tilt, 1.0))), 1.0 / 9.0)
                })
            }
        };
        let lit = match s.kind {
            Kind::Lamp => s.glow,
            Kind::Metal => [0, 1, 2].map(|i| s.colour[i] * gloss[i]),
            Kind::Paint => {
                let (on, coat) = (lying.towards(n), seen(s.coat_rough, n));
                let (own, over) = (fresnel(s.level, dot(n, to_eye)), fresnel(0.5, dot(n, to_eye)));
                [0, 1, 2].map(|i| {
                    s.colour[i] * on[i] * (1.0 - 0.5 * shade) + own * gloss[i] + over * s.coat * coat[i] + s.glow[i]
                })
            }
        };
        let [r, g, b] = lit.map(|v| img::srgb_encode((v * light).max(0.0)));
        [r, g, b, 1.0]
    };
    let data = in_parts(h, |y| (0..w).flat_map(|x| pixel(x, y)).collect::<Vec<f32>>()).concat();
    Ok(Img { w, h, c: 4, data })
}

/// Draws `scene` into `folder`, finished to 1:1 as a plate is, and says what it reads. Returns what ends
/// the run: nothing after this scene can go on without its render.
pub(super) fn show(scene: &Scene, folder: &Path) -> Result<ForgeError> {
    let start = Instant::now();
    std::fs::create_dir_all(folder).map_err(|e| io_err(folder, e))?;
    let master = draw(scene)?;
    // The film's rig has its own finish.
    let film = scene.rig.lights.iter().any(|l| l.name == "cyc_n");
    let knee = if film {
        Some(FILM_KNEE)
    } else {
        ship::roll_off(gate::Level::Normal)
    };
    let to_one = scene.frame.scale.round().max(1.0) as usize;
    let plate = ship::finish(&master, to_one, knee, 1);
    let to = folder.join(format!("{}.png", scene.name));
    img::save_png(&plate, &to, false, true)?;
    println!(
        "  sketch: {} ({}x{}, {:.1} s on the processor)\n  {}",
        to.display(),
        plate.w,
        plate.h,
        start.elapsed().as_secs_f32(),
        gate::check(&plate, gate::Level::Normal)
    );
    println!(
        "  shape, heights, layout and lamps only: no grain, no bounced light, no clear glass. Nothing was rendered"
    );
    Ok(ForgeError::Sketched(to.display().to_string()))
}

#[cfg(test)]
mod tests {
    use super::super::frame::Frame;
    use super::super::{film, mat};
    use super::*;

    /// The mean light over a square of `r` px round `at` (local px), linear.
    fn light(im: &Img, s: &Scene, at: [f32; 2], r: f32) -> f32 {
        let k = s.frame.scale;
        let [x, y] = [at[0] - s.frame.x, at[1] - s.frame.y];
        let range = |v: f32| ((v - r) * k) as usize..((v + r) * k) as usize;
        let (mut sum, mut n) = (0.0, 0.0);
        for j in range(y) {
            for i in range(x) {
                sum += (0..3).map(|c| img::srgb_decode(im.get(i, j, c))).sum::<f32>() / 3.0;
                n += 1.0;
            }
        }
        sum / n
    }

    fn stage(parts: Vec<Part>) -> Scene {
        let mut s = Scene::new("stage", Frame::rect(-100.0, -100.0, 200.0, 200.0));
        s.rig = Rig::film(1180.0);
        s.rig.exposure = -3.0;
        s.parts = parts;
        s
    }

    fn satin() -> Mat {
        film::Metals::aluminium().body
    }

    #[test]
    fn a_flat_satin_face_has_the_tone_it_has_in_the_film() {
        let s = stage(vec![Part::face("plate", [0.0, 0.0], 0.0, 90.0, satin())]);
        let im = draw(&s).unwrap();
        let face = light(&im, &s, [0.0, 0.0], 10.0);
        // The film's housing reads about 0.08 at the same -3 stops.
        assert!((0.055..0.105).contains(&face), "{face}");
        assert_eq!(im.get(2, 2, 3), 0.0, "nothing beside it");
    }

    #[test]
    fn a_tall_part_shades_the_side_away_from_the_key() {
        let paint = mat::matte([0.5; 3]).named("paint");
        let post = Outline::circle([0.0, 0.0], 12.0);
        let s = stage(vec![
            Part::face("floor", [0.0, 0.0], 0.0, 95.0, paint.clone()),
            Part::extrude("post", post, 0.0, 30.0, 2.0, paint),
        ]);
        let im = draw(&s).unwrap();
        // The key stands at the upper left.
        let (away, near) = (light(&im, &s, [17.0, 17.0], 3.0), light(&im, &s, [-17.0, -17.0], 3.0));
        assert!(away < 0.8 * near, "{away} against {near}");
    }

    #[test]
    fn the_higher_part_hides_the_lower_and_glass_hides_nothing() {
        let (dark, bright) = (
            mat::matte([0.02; 3]).named("dark"),
            mat::matte([0.8; 3]).named("bright"),
        );
        let mut s = stage(vec![
            Part::face("low", [0.0, 0.0], 0.0, 80.0, dark),
            Part::face("high", [0.0, 0.0], 5.0, 20.0, bright),
        ]);
        let read = |s: &Scene| light(&draw(s).unwrap(), s, [0.0, 0.0], 5.0);
        let before = read(&s);
        assert!(before > 5.0 * light(&draw(&s).unwrap(), &s, [40.0, 0.0], 5.0));
        let pane = Outline::circle([0.0, 0.0], 30.0);
        s.parts
            .push(Part::extrude("pane", pane, 10.0, 4.0, 1.0, mat::glass([0.9; 3])));
        assert_eq!(read(&s), before);
        s.parts[1] = s.parts[1].clone().unseen();
        assert!(read(&s) < 0.3 * before, "a part that is not in the picture");
    }

    #[test]
    fn a_turned_disc_shines_towards_the_key_and_away_from_it() {
        let spun = mat::spun([0.6; 3]).set("across", true);
        let s = stage(vec![Part::face("disc", [0.0, 0.0], 0.0, 90.0, spun)]);
        let im = draw(&s).unwrap();
        let at = |deg: f32| {
            light(
                &im,
                &s,
                [60.0 * deg.to_radians().cos(), 60.0 * deg.to_radians().sin()],
                5.0,
            )
        };
        // The key's side is 225 degrees clockwise from 3 o'clock.
        let (bright, dark) = (0.5 * (at(225.0) + at(45.0)), 0.5 * (at(135.0) + at(315.0)));
        assert!(bright > 1.3 * dark, "{bright} against {dark}");
    }

    #[test]
    fn a_tilted_camera_is_refused() {
        let mut s = stage(vec![Part::face("plate", [0.0, 0.0], 0.0, 90.0, satin())]);
        s.frame = s.frame.ortho_tilt(20.0);
        assert!(draw(&s).is_err());
    }
}
