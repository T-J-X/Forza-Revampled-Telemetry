// Scratch path tracer for the GeodesicWell board: the hoop (steel tray, glass light tube), the limiter's lens and the steel ball,
// seen through the board's own camera. Processor only. usage: gwtrace SCENE...   (each scene names its own output file)
use std::ops::{Add, Mul, Neg, Sub};
use std::sync::atomic::{AtomicUsize, Ordering};
#[derive(Clone, Copy, Debug, Default)]
struct V(f32, f32, f32);
impl Add for V { type Output = V; fn add(self, b: V) -> V { V(self.0 + b.0, self.1 + b.1, self.2 + b.2) } }
impl Sub for V { type Output = V; fn sub(self, b: V) -> V { V(self.0 - b.0, self.1 - b.1, self.2 - b.2) } }
impl Mul<f32> for V { type Output = V; fn mul(self, k: f32) -> V { V(self.0 * k, self.1 * k, self.2 * k) } }
impl Mul<V> for V { type Output = V; fn mul(self, b: V) -> V { V(self.0 * b.0, self.1 * b.1, self.2 * b.2) } }
impl Neg for V { type Output = V; fn neg(self) -> V { V(-self.0, -self.1, -self.2) } }
impl V {
    fn dot(self, b: V) -> f32 { self.0 * b.0 + self.1 * b.1 + self.2 * b.2 }
    fn cross(self, b: V) -> V { V(self.1 * b.2 - self.2 * b.1, self.2 * b.0 - self.0 * b.2, self.0 * b.1 - self.1 * b.0) }
    fn len(self) -> f32 { self.dot(self).sqrt() }
    fn norm(self) -> V { self * (1.0 / self.len().max(1e-20)) }
    fn max(self) -> f32 { self.0.max(self.1).max(self.2) }
}
struct Rng(u64);
impl Rng { fn f(&mut self) -> f32 { self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); let x = (((self.0 >> 18) ^ self.0) >> 27) as u32; let r = (self.0 >> 59) as u32; (x.rotate_right(r) >> 8) as f32 / 16777216.0 } }

struct Lamp { c: V, r: V, u: V, hw: f32, hh: f32, col: V }
struct Scene {
    x0: f32, y0: f32, w: usize, h: usize, zoom: f32, spp: u32, f: f32, hor: f32, eye: f32,
    zc: f32, s: f32, d: f32, wx: f32, wz: f32, tx: f32, tz: f32,
    ball: V, ball_r: f32, c: V, u: V, n: V, q: V, gap: Option<(f32, f32)>, clip: [f32; 3],
    lut: Vec<V>, cell: f32, px: f32, pz: f32, line: V, cup: V, cupk: [f32; 4], thread: f32, jewel: f32, jewel_col: V, jw: f32, tube: f32, wide: [f32; 2], lamps: Vec<Lamp>, out: String,
}
fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
fn rbox(x: f32, y: f32, hx: f32, hy: f32, r: f32) -> f32 { let (a, b) = (x.abs() - hx + r, y.abs() - hy + r); a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - r }
fn smax(a: f32, b: f32, k: f32) -> f32 { let h = (k - (a - b).abs()).max(0.0) / k; a.max(b) + h * h * k * 0.25 }
const SHEET: u8 = 1; const BALL: u8 = 2; const TRAY: u8 = 3; const TUBE: u8 = 4; const SEAT: u8 = 5; const DOME: u8 = 6; const CORE: u8 = 7; const CUP: u8 = 8; const CLIP: u8 = 9;
impl Scene {
    fn sheet(&self, x: f32, z: f32) -> f32 { let (a, b) = ((x - self.wx) / self.s, (z - self.zc - self.wz) / self.s); let r = a * a + b * b; if r > 40.0 { return 0.0; } -self.d * (1.0 + self.tx * a + self.tz * b) * (-0.5 * r).exp() }
    /// hoop frame: right in its plane, up from it, ahead in it, all from its centre
    fn hoop(&self, p: V) -> (f32, f32, f32) { let q = p - self.c; (q.dot(self.u), q.dot(self.n), q.dot(self.q)) }
    fn cut(&self, a: f32, b: f32) -> f32 { match self.gap { None => -1e9, Some((c, g)) => { let t = a.atan2(-b); let mut e = (t - c).abs(); if e > std::f32::consts::PI { e = 2.0 * std::f32::consts::PI - e; } (g - e) * self.s } } }
    fn tray(&self, a: f32, b: f32) -> f32 { let k = self.tube / 7.4; /* a turned bezel: polished lip, broad satin flank outside, a shorter one with a step inside */ let flank = a.abs() * 0.5495 + b * 0.8357 - 13.165 * k; let body = smax(smax(flank, b - 8.6 * k, 1.5 * k), (a - self.wide[0]).max(-self.wide[1] - a), 1.2 * k); smax(body, -rbox(a, b - 9.6 * k, 8.8 * k, 6.4 * k, 1.0 * k), 1.2 * k) }
    fn tubed(&self, a: f32, b: f32) -> f32 { a.hypot(b - 1.15 * self.tube) - self.tube }
    fn clips(&self, x: f32, z: f32, a: f32, y: f32) -> f32 { let [first, step, last] = self.clip; if step <= 0.0 { return 1e9; } let t = x.atan2(-z).abs(); let k = (((t - first) / step).round() * step + first).clamp(first, last); let along = (t - k).abs() * self.s; smax(self.tubed(a, y) - 1.5 * self.tube / 7.4, along - 1.9 * self.tube / 7.4, 0.9) }
    fn dome(&self, q: f32, b: f32) -> f32 { let k = self.jw / 33.0; let (rx, ry) = (27.0 * k, 17.0 * k); let y = b - 5.0 * k; let k0 = (q / rx).hypot(y / ry); let k1 = (q / (rx * rx)).hypot(y / (ry * ry)); if k0 < 1e-3 { -ry } else { k0 * (k0 - 1.0) / k1.max(1e-6) } }
    fn seat(&self, q: f32, b: f32) -> f32 { let k = self.jw / 33.0; smax(rbox(q, b - 3.0 * k, 33.0 * k, 7.0 * k, 3.0 * k), -rbox(q, b - 16.0 * k, 28.0 * k, 11.0 * k, 1.5 * k), 1.4 * k) }
    fn outside(&self, p: V) -> (f32, u8) {
        let mut best = ((p.1 - self.sheet(p.0, p.2)) * 0.93, SHEET);
        let e = (p - self.ball).len() - self.ball_r; if e < best.0 { best = (e, BALL); }
        let (x, y, z) = self.hoop(p); let a = x.hypot(z) - self.s;
        let far = a.hypot(y) - 38.0 * (self.tube / 7.4).max(1.0); if far < best.0 {
            if far > 12.0 && (x.hypot(z - self.s)) > 90.0 { return (far, TRAY); }
            let cut = self.cut(x, z);
            let t = self.tray(a, y).max(cut); if t < best.0 { best = (t, TRAY); }
            let t = self.tubed(a, y).max(cut); if t < best.0 { best = (t, TUBE); }
            if best.0 < 4.0 && best.1 != SHEET { let t = self.clips(x, z, a, y).max(cut).max(1.0 - y); if t < best.0 { best = (t, CLIP); } }
            let q = x.hypot(z - self.s); if q > 90.0 { return best; }
            let t = self.seat(q, y); if t < best.0 { best = (t, SEAT); }
            // the lens hides the tube where the arms meet
            let t = self.dome(q, y).max(3.0 * self.jw / 33.0 - y); if t < best.0 { best = (t, DOME); }
        }
        best
    }
    fn inside(&self, p: V, g: u8) -> (f32, u8) {
        let (x, y, z) = self.hoop(p);
        if g == TUBE { let a = x.hypot(z) - self.s; let t = self.tubed(a, y); let c = a.hypot(y - 1.15 * self.tube) - 0.40 * self.tube; if c < -t { (c, CORE) } else { (-t, TUBE) } }
        else { let q = x.hypot(z - self.s); let t = -self.dome(q, y); let c = y - 3.0 * self.jw / 33.0; if c < t { (c, CUP) } else { (t, DOME) } }
    }
    fn dist(&self, p: V, g: u8) -> (f32, u8) { if g == 0 { self.outside(p) } else { self.inside(p, g) } }
    fn normal(&self, p: V, g: u8) -> V { let e = 0.05; let k = [V(1.0, -1.0, -1.0), V(-1.0, -1.0, 1.0), V(-1.0, 1.0, -1.0), V(1.0, 1.0, 1.0)]; let mut n = V::default(); for q in k { n = n + q * self.dist(p + q * e, g).0; } n.norm() }
    fn env(&self, d: V) -> V {
        let over = 0.55 * smooth(0.35, 0.95, d.1); let back = 0.45 * smooth(0.0, 0.25, d.1) * smooth(0.80, 0.35, d.1) * smooth(-0.2, 0.8, d.2);
        V(0.96, 0.99, 1.05) * ((over + back) * (1.0 - 0.40 * d.0))
    }
    fn light_at(&self, t: f32) -> V { let n = self.lut.len() as f32; let x = ((t / std::f32::consts::PI + 1.0) * 0.5).clamp(0.0, 0.99999) * (n - 1.0); let i = x as usize; self.lut[i] * (1.0 - x.fract()) + self.lut[(i + 1).min(self.lut.len() - 1)] * x.fract() }
    /// the sheet as it shows in the metal: its lines, the light the arc throws on them, the lit bowl. (lamp part, tube part)
    fn cloth(&self, p: V) -> (V, V) {
        let (dx, dz) = (p.0 - self.wx, p.2 - self.zc - self.wz); let r = dx.hypot(dz); let t = dx.atan2(-dz);
        let line = |v: f32| { let k = (v / self.cell).rem_euclid(1.0); let e = k.min(1.0 - k) * self.cell; smooth(2.6, 1.2, e) };
        let g = line(p.0 - self.px).max(line(p.2 - self.pz)) * smooth(1500.0, 500.0, r);
        let d = (r - self.s).abs(); let near = 1.0 / (1.0 + (d / self.thread) * (d / self.thread));
        let shade = { let (q, b) = ((p - self.ball).len() / self.ball_r, 0.0f32); let k = (q * q - 1.0).max(b); 1.0 - 1.0 / (1.0 + k).powf(1.5) };
        let c = if r < self.s * 1.02 { let x = r / self.s; let k = &self.cupk; if x < 0.45 { k[0] + (k[1] - k[0]) * x / 0.45 } else if x < 0.8 { k[1] + (k[2] - k[1]) * (x - 0.45) / 0.35 } else { k[2] + (k[3] - k[2]) * (x - 0.8) / 0.2 } } else { 0.0 };
        (self.line * (g * shade), (self.light_at(t) * (0.10 * near * (0.25 + g)) + self.cup * c) * shade)
    }
    fn march(&self, o: V, d: V, g: u8, far: f32) -> Option<(f32, u8)> {
        let mut t = 0.0; for _ in 0..220 { let (e, m) = self.dist(o + d * t, g); if e < 0.045 { return Some((t, m)); } t += e.max(0.03); if t > far { return None; } } None
    }
    /// the fill in the hoop's steel, its clips, the lamp's seat and the skin of the glass tube
    fn once(&self, o: V, d: V) -> (V, f32) {
        let Some((t, m)) = self.march(o, d, 0, 6000.0) else { return (V::default(), 0.0) };
        if m == SHEET { return (V::default(), 0.0); }
        if m == BALL || m == DOME || m == CUP || m == CORE { return (V::default(), 1.0); }
        let p = o + d * t; let n = self.normal(p, 0);
        let f0 = match m {
            TUBE => V(0.04, 0.04, 0.04), SEAT => V(0.62, 0.60, 0.57), CLIP => V(0.58, 0.56, 0.53),
            _ => { let (x, y, z) = self.hoop(p); let k = self.tube / 7.4; let a = x.hypot(z) - self.s; if a.abs() > 8.9 * k { if y > 7.7 * k || a < 0.4 - self.wide[1] { V(0.62, 0.62, 0.625) } else { V(0.27, 0.275, 0.285) } } else { V(0.17, 0.17, 0.175) } }
        };
        let c = (-d.dot(n)).max(0.0); let r = (d + n * (2.0 * c)).norm(); let open = match self.march(p + n * 0.3, r, 0, 900.0) { None => 1.0, Some((q, _)) => 0.35 * smooth(0.0, 60.0, q) };
        ((f0 + (V(1.0, 1.0, 1.0) - f0) * (1.0 - c).powi(5)) * self.env(r) * open, 1.0)
    }
    /// radiance along a ray: lamps, tube. first = 0: nothing of the hardware was hit
    fn trace(&self, mut o: V, mut d: V, rng: &mut Rng) -> (V, V, f32) {
        let (mut thr, mut lamp, mut tube, mut g, mut hit) = (V(1.0, 1.0, 1.0), V::default(), V::default(), 0u8, 0.0);
        for bounce in 0..9 {
            let Some((t, m)) = self.march(o, d, g, if g == 0 { 6000.0 } else { 120.0 }) else { if g == 0 && hit > 0.0 { lamp = lamp + thr * self.env(d); } break; };
            let p = o + d * t;
            if g != 0 { let k = if g == TUBE { 0.030 * 7.4 / self.tube } else { 0.016 }; let a = (-k * t).exp(); thr = thr * a; }
            if m == SHEET { if bounce == 0 { return (lamp, tube, 0.0); } break; }
            if hit == 0.0 && (m == BALL || m == DOME || m == CUP) { return (lamp, tube, 1.0); }
            hit = 1.0;
            let mut n = self.normal(p, g);
            if m == CORE { let (x, _, z) = self.hoop(p); let e = self.light_at(x.atan2(-z)); if e.max() > 1e9 { let mu = (-d.dot(n)).max(0.0); tube = tube + thr * e * (0.20 + 1.15 * mu * mu * mu); break; } break; }
            if m == CUP { let (x, _, z) = self.hoop(p); let q = x.hypot(z - self.s) / (27.0 * self.jw / 33.0); if self.jewel > 0.0 && q < 0.92 { tube = tube + thr * self.jewel_col * (self.jewel * (1.15 - 0.4 * q)); break; } thr = thr * V(0.09, 0.09, 0.095) * (0.55 + 0.45 * q); d = ggx(d, n, 0.38, rng); o = p + n * 0.06; if d.dot(n) <= 0.0 { break; } continue; }
            if (m == TUBE || m == DOME) && g == 0 || g != 0 {
                let (n1, n2) = if g == 0 { (1.0, 1.50) } else { (1.50, 1.0) };
                if d.dot(n) > 0.0 { n = -n; }
                let c = -d.dot(n); let r = n1 / n2; let k = 1.0 - r * r * (1.0 - c * c);
                let fr = if k <= 0.0 { 1.0 } else { let ct = k.sqrt(); let a = (n1 * c - n2 * ct) / (n1 * c + n2 * ct); let b = (n1 * ct - n2 * c) / (n1 * ct + n2 * c); 0.5 * (a * a + b * b) };
                if rng.f() < fr { d = (d + n * (2.0 * c)).norm(); o = p + n * 0.06; } else { d = (d * r + n * (r * c - k.sqrt())).norm(); o = p - n * 0.06; g = if g == 0 { m } else { 0 }; }
                continue;
            }
            let (f0, rough) = match m {
                BALL => (V(0.672, 0.637, 0.585), 0.045),
                SEAT => (V(0.62, 0.60, 0.57), 0.09), CLIP => (V(0.58, 0.56, 0.53), 0.16),
                _ => { let (x, y, z) = self.hoop(p); let k = self.tube / 7.4; let a = x.hypot(z) - self.s; if a.abs() > 8.9 * k { if y > 7.7 * k || a < 0.4 - self.wide[1] { (V(0.62, 0.62, 0.625), 0.10) } else { (V(0.27, 0.275, 0.285), 0.30) } } else { (V(0.17, 0.17, 0.175), 0.26) } }
            };
            let v = -d; d = ggx(d, n, rough, rng); if d.dot(n) <= 0.0 { break; }
            let hv = (v + d).norm(); let c = (1.0 - v.dot(hv).clamp(0.0, 1.0)).powi(5); thr = thr * (f0 + (V(1.0, 1.0, 1.0) - f0) * c);
            o = p + n * 0.06; if bounce > 3 { let q = thr.max().min(0.95); if rng.f() > q { break; } thr = thr * (1.0 / q); }
        }
        (lamp, tube, hit)
    }
}
fn sphere(r: &mut Rng) -> V { let z = 1.0 - 2.0 * r.f(); let a = 6.2831853 * r.f(); let s = (1.0 - z * z).max(0.0).sqrt(); V(s * a.cos(), s * a.sin(), z) }
fn ggx(d: V, n: V, rough: f32, rng: &mut Rng) -> V { let a = rough * rough; let (u, v) = (rng.f(), rng.f()); let c = ((1.0 - u) / (1.0 + (a * a - 1.0) * u)).sqrt(); let s = (1.0 - c * c).max(0.0).sqrt(); let p = 6.2831853 * v; let t = if n.0.abs() < 0.8 { V(1.0, 0.0, 0.0) } else { V(0.0, 1.0, 0.0) }.cross(n).norm(); let b = n.cross(t); let h = (t * (s * p.cos()) + b * (s * p.sin()) + n * c).norm(); (d - h * (2.0 * d.dot(h))).norm() }
fn parse(path: &str) -> Scene {
    let text = std::fs::read_to_string(path).expect(path); let mut m = std::collections::HashMap::new(); let mut lamps = vec![];
    for l in text.lines() { let mut it = l.split_whitespace(); let Some(k) = it.next() else { continue }; let v: Vec<String> = it.map(String::from).collect(); if k == "lamp" { lamps.push(v); } else { m.insert(k.to_string(), v); } }
    let g = |k: &str| -> Vec<f32> { m.get(k).map(|v| v.iter().map(|x| x.parse().unwrap()).collect()).unwrap_or_default() };
    let clip = g("clip"); let (win, cam, well, ball, sheet, cupk, cup, jewel, gap, lut) = (g("win"), g("cam"), g("well"), g("ball"), g("sheet"), g("cupk"), g("cup"), g("jewel"), g("gap"), g("lut"));
    let e = (-0.5f32).exp(); let (s, d, tx, tz) = (well[1], well[2], well[5], well[6]);
    let (ax, az) = (-d * e * tx / s, -d * e * tz / s); let n = V(-ax, 1.0, -az).norm(); let u = (V(1.0, 0.0, 0.0) - n * n.0).norm(); let q = u.cross(n); let q = if q.2 < 0.0 { -q } else { q };
    let lamps = lamps.iter().map(|v| { let x: Vec<f32> = v.iter().map(|x| x.parse().unwrap()).collect(); let (az, el) = (x[0].to_radians(), x[1].to_radians()); let c = V(az.sin() * el.cos(), el.sin(), az.cos() * el.cos()); let mut r = V(0.0, 1.0, 0.0).cross(c).norm(); let mut up = c.cross(r).norm(); let a = x[7].to_radians(); let (r0, u0) = (r, up); r = r0 * a.cos() + u0 * a.sin(); up = u0 * a.cos() - r0 * a.sin(); Lamp { c, r, u: up, hw: x[2].to_radians().tan(), hh: x[3].to_radians().tan(), col: V(x[4], x[5], x[6]) } }).collect();
    Scene { x0: win[0], y0: win[1], w: (win[2] * win[4]) as usize, h: (win[3] * win[4]) as usize, zoom: win[4], spp: win[5] as u32, f: cam[0], hor: cam[1], eye: cam[2], zc: well[0], s, d, wx: well[3], wz: well[4], tx, tz,
        ball: V(ball[0], ball[1], ball[2]), ball_r: ball[3], c: V(well[3], -d * e, well[0] + well[4]), u, n, q, clip: if clip.len() == 3 { [clip[0], clip[1], clip[2]] } else { [0.0; 3] }, gap: if gap.len() == 2 { Some((gap[0], gap[1])) } else { None },
        lut: lut.chunks(3).map(|c| V(c[0], c[1], c[2])).collect(), cell: sheet[0], px: sheet[1], pz: sheet[2], line: V(sheet[3], sheet[3] * 1.02, sheet[3] * 1.05), thread: sheet[4], cup: V(cup[0], cup[1], cup[2]), cupk: [cupk[0], cupk[1], cupk[2], cupk[3]],
        jewel: jewel[0], jewel_col: V(jewel[1], jewel[2], jewel[3]), jw: jewel[4], tube: g("tube")[0], wide: [g("tube")[1], g("tube")[2]], lamps, out: m["out"][0].clone() }
}
fn main() {
    let threads: usize = std::env::var("THREADS").ok().and_then(|v| v.parse().ok()).unwrap_or(8);
    for path in std::env::args().skip(1) {
        let sc = parse(&path); let t0 = std::time::Instant::now(); let next = AtomicUsize::new(0); let sc = &sc; let next = &next;
        let rows: Vec<(usize, Vec<f32>)> = std::thread::scope(|sp| { let hs: Vec<_> = (0..threads).map(|_| sp.spawn(move || { let mut got = vec![]; loop {
            let y = next.fetch_add(1, Ordering::Relaxed); if y >= sc.h { return got; }
            let mut row = Vec::with_capacity(sc.w * 7);
            for x in 0..sc.w {
                let mut rng = Rng((y as u64 * 1_000_003 + x as u64) * 0x9E37_79B9_7F4A_7C15 + 77); for _ in 0..3 { rng.f(); }
                let (mut a, mut b, mut c) = (V::default(), V::default(), 0.0); let mut n = 0u32; let (mut m1, mut m2) = (0.0f32, 0.0f32);
                while n < 7 {
                    let (jx, jy) = (rng.f() + rng.f() - 1.0, rng.f() + rng.f() - 1.0);
                    let px = sc.x0 + (x as f32 + 0.5 + 0.7 * jx) / sc.zoom; let py = sc.y0 + (y as f32 + 0.5 + 0.7 * jy) / sc.zoom;
                    let d = V((px - 1920.0) / sc.f, -(py - sc.hor) / sc.f, 1.0).norm();
                    let (l, h) = sc.once(V(0.0, sc.eye, 0.0), d); let t = V::default();
                    let cap = |v: V, m: f32| { let k = v.max(); if k > m { v * (m / k) } else { v } };
                    let l = cap(l, 1.4); let q = l.max(); m1 += q; m2 += q * q; a = a + l; b = b + cap(t, 9.0); c += h; n += 1;
                    if n == 4 && c == 0.0 { break; }
                    // grainy metal gets more rays than clear glass or a clean highlight
                    if n >= sc.spp && n % 8 == 0 { let k = 1.0 / n as f32; let m = m1 * k; let se = ((m2 * k - m * m).max(0.0) * k).sqrt(); if se < 0.035 * (m + 0.02) { break; } }
                }
                let k = 1.0 / n as f32; row.extend([a.0 * k, a.1 * k, a.2 * k, b.0 * k, b.1 * k, b.2 * k, c * k]);
            }
            got.push((y, row));
        } })).collect(); hs.into_iter().flat_map(|h| h.join().unwrap()).collect() });
        let mut rows = rows; rows.sort_by_key(|r| r.0); let mut out = Vec::with_capacity(sc.w * sc.h * 28 + 8); out.extend((sc.w as u32).to_le_bytes()); out.extend((sc.h as u32).to_le_bytes());
        for (_, r) in &rows { for v in r { out.extend(v.to_le_bytes()); } }
        std::fs::write(&sc.out, out).unwrap(); eprintln!("{} {}x{} {} spp {:.1} s", path, sc.w, sc.h, sc.spp, t0.elapsed().as_secs_f32());
    }
}
