//! A small path tracer for look tests of hero parts on the CPU (scratch, never in the repo).
use crate::hero::{geom::Mesh, mat::Mat, part::{Part, Shape}, rig::Rig};
use serde_json::Value;
pub type V = [f32; 3];
fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn mul(a: V, k: f32) -> V { [a[0] * k, a[1] * k, a[2] * k] }
fn had(a: V, b: V) -> V { [a[0] * b[0], a[1] * b[1], a[2] * b[2]] }
fn dot(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn norm(a: V) -> V { let l = dot(a, a).sqrt(); if l > 1e-20 { mul(a, 1.0 / l) } else { [0.0, 0.0, 1.0] } }
#[derive(Clone, Copy, Debug, PartialEq)] pub enum Kind { Metal, Plastic, Glass, Glow }
#[derive(Clone, Copy, Debug)] pub struct M { pub kind: Kind, pub color: V, pub alpha: f32, pub spec: f32, pub coat: f32, pub ior: f32, pub glow: f32, pub aniso: f32, pub spun: bool, pub at: [f32; 2] }
fn num(m: &Mat, k: &str, d: f32) -> f32 { m.v.get(k).and_then(Value::as_f64).map_or(d, |v| v as f32) }
fn material(m: &Mat, at: [f32; 2]) -> M {
    let c = match m.v.get("color") { Some(Value::Array(a)) => [a[0].as_f64().unwrap() as f32, a[1].as_f64().unwrap() as f32, a[2].as_f64().unwrap() as f32], _ => [0.5; 3] };
    let kind = match m.v.get("kind").and_then(Value::as_str) { Some("metal") => Kind::Metal, Some("glass") => Kind::Glass, Some("emission") => Kind::Glow, _ => Kind::Plastic };
    let r = num(m, "rough", 0.5);
    M { kind, color: c, alpha: (r * r).max(0.0004), spec: num(m, "spec", 0.5), coat: num(m, "coat", 0.0), ior: num(m, "ior", 1.5), glow: num(m, "emit_strength", 0.0), aniso: num(m, "aniso", 0.0), spun: m.v.get("finish").and_then(Value::as_str) == Some("spun"), at }
}
#[derive(Clone, Copy)] struct Tri { p: V, e1: V, e2: V, n: [V; 3], mat: u16 }
#[derive(Clone, Copy)] struct Node { lo: V, hi: V, a: u32, n: u32 }
pub struct Lamp { c: V, t: V, b: V, n: V, a: [f32; 2], l: V, mirror: bool, soft: bool }
pub struct World { tris: Vec<Tri>, nodes: Vec<Node>, mats: Vec<M>, lamps: Vec<Lamp> }
fn push_mesh(out: &mut Vec<Tri>, m: &Mesh, at: [f32; 2], z: f32, base: u16, keep: &dyn Fn(V, V) -> bool) {
    let p: Vec<V> = m.verts.iter().map(|v| [v[0] + at[0], v[1] + at[1], v[2] + z]).collect();
    let mut vn = vec![[0.0f32; 3]; p.len()]; let mut fns = Vec::with_capacity(m.faces.len());
    for f in &m.faces { let mut n = [0.0f32; 3]; for i in 1..f.len() - 1 { n = add(n, cross(sub(p[f[i] as usize], p[f[0] as usize]), sub(p[f[i + 1] as usize], p[f[0] as usize]))); } fns.push(norm(n)); for i in f { vn[*i as usize] = add(vn[*i as usize], n); } }
    for (k, f) in m.faces.iter().enumerate() { for i in 1..f.len() - 1 {
        let id = [f[0] as usize, f[i] as usize, f[i + 1] as usize]; let (a, b, c) = (p[id[0]], p[id[1]], p[id[2]]);
        let lo = [a[0].min(b[0]).min(c[0]), a[1].min(b[1]).min(c[1]), 0.0]; let hi = [a[0].max(b[0]).max(c[0]), a[1].max(b[1]).max(c[1]), 0.0]; if !keep(lo, hi) { continue; }
        let n = if m.smooth { [norm(vn[id[0]]), norm(vn[id[1]]), norm(vn[id[2]])] } else { [fns[k]; 3] };
        out.push(Tri { p: a, e1: sub(b, a), e2: sub(c, a), n, mat: base + m.mats[k] as u16 }); } }
}
fn lathe(points: &[(f32, f32, u8, bool)], segs: usize) -> Mesh {
    // Rings are doubled at crisp points, as sharp edges do in Blender.
    let mut m = Mesh { smooth: true, ..Mesh::default() };
    let ring = |m: &mut Mesh, r: f32, z: f32| -> Vec<u32> { (0..segs).map(|k| { let a = std::f32::consts::TAU * k as f32 / segs as f32; m.verts.push([r * a.cos(), r * a.sin(), z]); m.verts.len() as u32 - 1 }).collect() };
    let mut last: Option<Vec<u32>> = None;
    for w in points.windows(2) { let (a, b) = (w[0], w[1]); let ra = match last.take() { Some(r) if !a.3 => r, _ => ring(&mut m, a.0, a.1) }; let rb = ring(&mut m, b.0, b.1);
        for k in 0..segs { let l = (k + 1) % segs; m.faces.push(vec![ra[k], ra[l], rb[l], rb[k]]); m.mats.push(a.2); } last = Some(rb); }
    m
}
impl World {
    pub fn new(parts: &[Part], rig: &Rig, mirror: &[&str], soft: &[&str], window: [f32; 4]) -> Self {
        let keep = move |lo: V, hi: V| hi[0] > window[0] && lo[0] < window[0] + window[2] && hi[1] > window[1] && lo[1] < window[1] + window[3];
        let (mut tris, mut mats) = (Vec::new(), Vec::new());
        for p in parts { let base = mats.len() as u16; mats.extend(p.mats.iter().map(|m| material(m, p.at)));
            match &p.shape { Shape::Mesh(m) => push_mesh(&mut tris, m, p.at, p.z, base, &keep),
                Shape::Lathe(q) => { let pts: Vec<_> = q.points.iter().map(|a| (a.r, a.z, a.mat, a.sharp)).collect(); let big = pts.iter().map(|a| a.0).fold(0.0, f32::max); push_mesh(&mut tris, &lathe(&pts, if big > 40.0 { 384 } else { 64 }), p.at, p.z, base, &keep); }
                Shape::Extrude { outline, thick, bevel } => { let n = outline.points.len() as u32; let c = outline.points.iter().fold([0.0f32; 2], |s, q| [s[0] + q[0] / n as f32, s[1] + q[1] / n as f32]); let mut m = Mesh { smooth: false, ..Mesh::default() };
                    for (inset, z) in [(0.0, 0.0), (0.0, thick - bevel), (*bevel, *thick)] { for q in &outline.points { let d = [c[0] - q[0], c[1] - q[1]]; let l = d[0].hypot(d[1]); m.verts.push([q[0] + d[0] / l * inset, q[1] + d[1] / l * inset, z]); } }
                    for r in 0..2u32 { for k in 0..n { let l = (k + 1) % n; m.faces.push(vec![r * n + k, r * n + l, (r + 1) * n + l, (r + 1) * n + k]); m.mats.push(0); } } m.faces.push((2 * n..3 * n).collect()); m.mats.push(0); push_mesh(&mut tris, &m, [0.0; 2], p.z, base, &keep); } } }
        for t in &mut tris { let g = cross(t.e1, t.e2); let s: f32 = t.n.iter().map(|n| dot(*n, g)).sum(); let _ = s; }
        let k = 2f32.powf(rig.exposure);
        let lamps = rig.lights.iter().map(|g| { let (az, el) = (g.az.to_radians(), g.el.to_radians()); let n = [az.cos() * el.cos(), az.sin() * el.cos(), el.sin()]; let t = [-az.sin(), az.cos(), 0.0]; let c = add(rig.target, mul(n, g.dist));
            let l = g.power * 10.0 * g.dist * g.dist / (std::f32::consts::PI * g.size[0] * g.size[1]) * k; Lamp { c, t, b: cross(n, t), n: mul(n, -1.0), a: g.size, l: mul(g.color, l), mirror: mirror.iter().any(|m| g.name.starts_with(m)), soft: soft.iter().any(|m| g.name.starts_with(m)) } }).collect();
        let mut w = World { tris, nodes: vec![], mats, lamps }; w.build(); w
    }
    fn build(&mut self) {
        let n = self.tris.len(); let mut id: Vec<u32> = (0..n as u32).collect(); let bx: Vec<(V, V, V)> = self.tris.iter().map(|t| { let (a, b, c) = (t.p, add(t.p, t.e1), add(t.p, t.e2)); let mut lo = a; let mut hi = a; for q in [b, c] { for i in 0..3 { lo[i] = lo[i].min(q[i]); hi[i] = hi[i].max(q[i]); } } (lo, hi, mul(add(lo, hi), 0.5)) }).collect();
        self.nodes.push(Node { lo: [0.0; 3], hi: [0.0; 3], a: 0, n: n as u32 }); let mut stack = vec![0usize];
        while let Some(k) = stack.pop() { let (s, c) = (self.nodes[k].a as usize, self.nodes[k].n as usize); let (mut lo, mut hi, mut cl, mut ch) = ([f32::MAX; 3], [f32::MIN; 3], [f32::MAX; 3], [f32::MIN; 3]);
            for i in &id[s..s + c] { let b = &bx[*i as usize]; for q in 0..3 { lo[q] = lo[q].min(b.0[q]); hi[q] = hi[q].max(b.1[q]); cl[q] = cl[q].min(b.2[q]); ch[q] = ch[q].max(b.2[q]); } } self.nodes[k].lo = lo; self.nodes[k].hi = hi; if c <= 4 { continue; }
            let area = |l: V, h: V| { let d = sub(h, l); d[0] * d[1] + d[1] * d[2] + d[2] * d[0] }; let mut best = (f32::MAX, 0usize, 0.0f32);
            for ax in 0..3 { let ext = ch[ax] - cl[ax]; if ext < 1e-6 { continue; } const B: usize = 12; let mut bins = [([f32::MAX; 3], [f32::MIN; 3], 0u32); B]; for i in &id[s..s + c] { let b = &bx[*i as usize]; let g = (((b.2[ax] - cl[ax]) / ext * B as f32) as usize).min(B - 1); for q in 0..3 { bins[g].0[q] = bins[g].0[q].min(b.0[q]); bins[g].1[q] = bins[g].1[q].max(b.1[q]); } bins[g].2 += 1; }
                for cut in 1..B { let mut r = [([f32::MAX; 3], [f32::MIN; 3], 0u32); 2]; for (g, b) in bins.iter().enumerate() { let h = usize::from(g >= cut); for q in 0..3 { r[h].0[q] = r[h].0[q].min(b.0[q]); r[h].1[q] = r[h].1[q].max(b.1[q]); } r[h].2 += b.2; } if r[0].2 == 0 || r[1].2 == 0 { continue; } let cost = area(r[0].0, r[0].1) * r[0].2 as f32 + area(r[1].0, r[1].1) * r[1].2 as f32; if cost < best.0 { best = (cost, ax, cl[ax] + ext * cut as f32 / B as f32); } } }
            if best.0 == f32::MAX { continue; } let part = &mut id[s..s + c]; let mut m = 0; for i in 0..c { if bx[part[i] as usize].2[best.1] < best.2 { part.swap(i, m); m += 1; } } if m == 0 || m == c { continue; }
            let l = self.nodes.len(); self.nodes.push(Node { lo, hi, a: s as u32, n: m as u32 }); self.nodes.push(Node { lo, hi, a: (s + m) as u32, n: (c - m) as u32 }); self.nodes[k].a = l as u32; self.nodes[k].n = 0; stack.push(l); stack.push(l + 1); }
        self.tris = id.iter().map(|i| self.tris[*i as usize]).collect();
    }
    fn hit(&self, o: V, d: V, mut far: f32, any: bool) -> Option<(f32, usize, f32, f32)> {
        if self.tris.is_empty() { return None; } let inv = [1.0 / d[0], 1.0 / d[1], 1.0 / d[2]]; let mut st = [0u32; 64]; let mut sp = 1; let mut best = None;
        while sp > 0 { sp -= 1; let n = &self.nodes[st[sp] as usize]; let (mut t0, mut t1) = (1e-3f32, far); for i in 0..3 { let (a, b) = ((n.lo[i] - o[i]) * inv[i], (n.hi[i] - o[i]) * inv[i]); t0 = t0.max(a.min(b)); t1 = t1.min(a.max(b)); } if t0 > t1 * 1.00001 { continue; }
            if n.n == 0 { st[sp] = n.a; st[sp + 1] = n.a + 1; sp += 2; continue; }
            for i in n.a as usize..(n.a + n.n) as usize { let t = &self.tris[i]; let h = cross(d, t.e2); let det = dot(t.e1, h); if det.abs() < 1e-12 { continue; } let f = 1.0 / det; let s = sub(o, t.p); let u = f * dot(s, h); if !(0.0..=1.0).contains(&u) { continue; } let q = cross(s, t.e1); let v = f * dot(d, q); if v < 0.0 || u + v > 1.0 { continue; } let k = f * dot(t.e2, q); if k > 1e-3 && k < far { if any { return Some((k, i, u, v)); } far = k; best = Some((k, i, u, v)); } } }
        best
    }
    fn lamp_hit(&self, o: V, d: V, far: f32, glossy: bool) -> Option<(f32, usize)> { let mut b: Option<(f32, usize)> = None; for (i, l) in self.lamps.iter().enumerate() { if (l.mirror && !glossy) || (l.soft && glossy) { continue; } let c = dot(d, l.n); if c >= 0.0 { continue; } let t = dot(sub(l.c, o), l.n) / c; if t < 1e-3 || t > far || b.is_some_and(|x| x.0 < t) { continue; } let q = sub(add(o, mul(d, t)), l.c); if dot(q, l.t).abs() < l.a[0] * 0.5 && dot(q, l.b).abs() < l.a[1] * 0.5 { b = Some((t, i)); } } b }
    fn light_pdf(&self, i: usize, o: V, d: V, t: f32, n_lamps: f32) -> f32 { let l = &self.lamps[i]; let _ = o; t * t / ((-dot(d, l.n)).max(1e-6) * l.a[0] * l.a[1] * n_lamps) }
    pub fn trace(&self, mut o: V, mut d: V, rng: &mut Rng) -> [f32; 4] {
        let (mut col, mut thr, mut alpha) = ([0.0f32; 3], [1.0f32; 3], 0.0); let (mut pdf, mut glossy, mut clear) = (0.0f32, false, true); let nl = self.lamps.len() as f32;
        for depth in 0..9 {
            let h = self.hit(o, d, 1e9, false); let far = h.map_or(1e9, |x| x.0);
            if depth > 0 { if let Some((t, i)) = self.lamp_hit(o, d, far, glossy) { let w = if pdf > 0.0 { let q = self.light_pdf(i, o, d, t, nl); pdf * pdf / (pdf * pdf + q * q) } else { 1.0 }; let mut e = mul(had(thr, self.lamps[i].l), w); if depth > 1 { let m = e[0].max(e[1]).max(e[2]); if m > 2.5 { e = mul(e, 2.5 / m); } } col = add(col, e); break; } }
            let Some((t, i, u, v)) = h else { break }; let tr = &self.tris[i]; let m = self.mats[tr.mat as usize]; if clear { alpha = 1.0; } if m.kind != Kind::Glass { clear = false; }
            let p = add(o, mul(d, t)); let mut g = norm(cross(tr.e1, tr.e2)); let mut n = norm(add(add(mul(tr.n[0], 1.0 - u - v), mul(tr.n[1], u)), mul(tr.n[2], v))); if dot(n, g) < 0.0 { n = mul(n, -1.0); } let inside = dot(d, g) > 0.0; if inside { g = mul(g, -1.0); n = mul(n, -1.0); } let wo = mul(d, -1.0); if dot(n, wo) <= 0.01 { n = norm(add(n, mul(wo, 0.02 - dot(n, wo)))); }
            if m.kind == Kind::Glow { col = add(col, had(thr, mul(m.color, m.glow))); break; }
            if m.kind == Kind::Glass { let eta = if inside { m.ior } else { 1.0 / m.ior }; let c = dot(n, wo); let s2 = eta * eta * (1.0 - c * c); let f = if s2 >= 1.0 { 1.0 } else { let ct = (1.0 - s2).sqrt(); let (a, b) = if inside { (m.ior, 1.0) } else { (1.0, m.ior) }; let rs = (a * c - b * ct) / (a * c + b * ct); let rp = (a * ct - b * c) / (a * ct + b * c); 0.5 * (rs * rs + rp * rp) };
                if rng.f() < f { d = norm(sub(mul(n, 2.0 * c), wo)); o = add(p, mul(g, 2e-3)); } else { d = norm(sub(mul(n, eta * c - (1.0 - s2).sqrt()), mul(wo, eta))); o = sub(p, mul(g, 2e-3)); if !inside { thr = had(thr, m.color); } } glossy = true; pdf = 0.0; continue; }
            // lobes: coat, specular, diffuse
            let c = dot(n, wo).max(0.01); let sch = |f0: f32| f0 + (1.0 - f0) * (1.0 - c).powi(5); let coat = if m.coat > 0.0 { m.coat * sch(0.04) } else { 0.0 };
            let f0 = 0.08 * m.spec; let f0s = if m.kind == Kind::Metal { 1.0 } else if m.spec <= 0.0 { 0.0 } else { (f0 + (1.0 - f0) * (1.0 - c).powi(5) * (1.0 - m.alpha.sqrt()).powi(2)).max(0.08) }; let schlick = |k: f32| if m.kind == Kind::Metal { 1.0 } else { (f0 + (1.0 - f0) * (1.0 - k.clamp(0.0, 1.0)).powi(5)) / f0s }; let r = rng.f(); let o2 = add(p, mul(g, 2e-3));
            let (al, tint, lobe_p) = if r < coat { (0.0004, [1.0; 3], 1.0) } else if m.kind == Kind::Metal || r < coat + (1.0 - coat) * f0s { let k = (1.0 - c).powi(5); let tint = if m.kind == Kind::Metal { [m.color[0] + (1.0 - m.color[0]) * k, m.color[1] + (1.0 - m.color[1]) * k, m.color[2] + (1.0 - m.color[2]) * k] } else { [1.0; 3] }; (m.alpha, tint, 1.0) } else { (-1.0, m.color, 1.0) }; let _ = lobe_p; o = o2;
            let up = if n[2].abs() < 0.99 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] }; let mut tx = norm(cross(up, n)); if m.spun { let q = [p[0] - m.at[0], p[1] - m.at[1], 0.0]; let w = [-q[1], q[0], 0.0]; tx = norm(sub(w, mul(n, dot(w, n)))); } let ty = cross(n, tx);
            if al < 0.0 { // diffuse
                if let Some(l) = self.sample_lamp(o2, rng, false) { let (dir, dist, li, plight) = l; let cs = dot(n, dir); if cs > 0.0 && dot(g, dir) > 0.0 && self.hit(o2, dir, dist - 0.01, true).is_none() { let pb = cs / std::f32::consts::PI; let w = plight * plight / (plight * plight + pb * pb); let mut e = mul(had(had(thr, tint), self.lamps[li].l), w * cs / std::f32::consts::PI / plight); if depth > 0 { let q = e[0].max(e[1]).max(e[2]); if q > 2.5 { e = mul(e, 2.5 / q); } } col = add(col, e); } }
                let (a, b) = (rng.f(), rng.f() * std::f32::consts::TAU); let rr = a.sqrt(); let z = (1.0 - a).sqrt(); d = norm(add(add(mul(tx, rr * b.cos()), mul(ty, rr * b.sin())), mul(n, z))); if dot(d, g) <= 0.0 { break; } thr = had(thr, tint); pdf = z / std::f32::consts::PI; glossy = false;
            } else if al <= 0.0025 { d = norm(sub(mul(n, 2.0 * c), wo)); if dot(d, g) <= 0.0 { break; } thr = mul(had(thr, tint), if al < 0.0005 { 1.0 } else { schlick(c) }); pdf = 0.0; glossy = true;
            } else { let (ax, ay) = if m.aniso > 0.0 { let k = (1.0 - 0.9 * m.aniso).sqrt(); ((al / k).min(1.0), al * k) } else { (al, al) };
                let lw = [dot(wo, tx), dot(wo, ty), c];
                let dg = |h: V| { let e = (h[0] / ax).powi(2) + (h[1] / ay).powi(2) + h[2] * h[2]; 1.0 / (std::f32::consts::PI * ax * ay * e * e) }; let lam = |w: V| { let e = ((w[0] * ax).powi(2) + (w[1] * ay).powi(2)) / (w[2] * w[2]); 0.5 * ((1.0 + e).sqrt() - 1.0) };
                if let Some(l) = self.sample_lamp(o2, rng, true) { let (dir, dist, li, plight) = l; let li3 = [dot(dir, tx), dot(dir, ty), dot(dir, n)]; if li3[2] > 0.0 && dot(g, dir) > 0.0 && self.hit(o2, dir, dist - 0.01, true).is_none() { let hh = norm(add(lw, li3)); let dd = dg(hh); let g2 = 1.0 / (1.0 + lam(lw) + lam(li3)); let f = dd * g2 / (4.0 * lw[2] * li3[2]); let g1 = 1.0 / (1.0 + lam(lw)); let pb = g1 * dd * dot(lw, hh).max(0.0) / lw[2] / (4.0 * dot(lw, hh).max(1e-4)); let w = plight * plight / (plight * plight + pb * pb); let mut e = mul(had(had(thr, tint), self.lamps[li].l), w * f * li3[2] / plight * schlick(dot(lw, hh))); if depth > 0 { let q = e[0].max(e[1]).max(e[2]); if q > 2.5 { e = mul(e, 2.5 / q); } } col = add(col, e); } }
                // VNDF
                let vh = norm([ax * lw[0], ay * lw[1], lw[2]]); let ls = vh[0] * vh[0] + vh[1] * vh[1]; let t1 = if ls > 0.0 { mul([-vh[1], vh[0], 0.0], 1.0 / ls.sqrt()) } else { [1.0, 0.0, 0.0] }; let t2 = cross(vh, t1); let (r1, ph) = (rng.f().sqrt(), rng.f() * std::f32::consts::TAU); let (a, b0) = (r1 * ph.cos(), r1 * ph.sin()); let s = 0.5 * (1.0 + vh[2]); let b = (1.0 - s) * (1.0 - a * a).max(0.0).sqrt() + s * b0; let nh = add(add(mul(t1, a), mul(t2, b)), mul(vh, (1.0 - a * a - b * b).max(0.0).sqrt())); let hh = norm([ax * nh[0], ay * nh[1], nh[2].max(0.0)]);
                let k = dot(lw, hh); let li3 = sub(mul(hh, 2.0 * k), lw); if li3[2] <= 0.0 { break; } let g1 = 1.0 / (1.0 + lam(lw)); let g2 = 1.0 / (1.0 + lam(lw) + lam(li3)); pdf = g1 * dg(hh) / (4.0 * lw[2]); thr = mul(had(thr, tint), g2 / g1 * schlick(k)); d = norm(add(add(mul(tx, li3[0]), mul(ty, li3[1])), mul(n, li3[2]))); if dot(d, g) <= 0.0 { break; } glossy = true; }
            if thr[0].max(thr[1]).max(thr[2]) < 0.002 { break; }
        }
        [col[0], col[1], col[2], alpha]
    }
    fn sample_lamp(&self, o: V, rng: &mut Rng, glossy: bool) -> Option<(V, f32, usize, f32)> { let i = ((rng.f() * self.lamps.len() as f32) as usize).min(self.lamps.len() - 1); let l = &self.lamps[i]; if (l.mirror && !glossy) || (l.soft && glossy) { return None; } let q = add(add(l.c, mul(l.t, (rng.f() - 0.5) * l.a[0])), mul(l.b, (rng.f() - 0.5) * l.a[1])); let v = sub(q, o); let t = dot(v, v).sqrt(); let d = mul(v, 1.0 / t); if dot(d, l.n) >= 0.0 { return None; } Some((d, t, i, self.light_pdf(i, o, d, t, self.lamps.len() as f32))) }
    pub fn count(&self) -> usize { self.tris.len() }
}
pub struct Rng(pub u64);
impl Rng { pub fn f(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; ((self.0 >> 40) as f32) / 16_777_216.0 } }
/// Linear RGBA, premultiplied, `scale` samples of the picture per px of \`window\`.
pub fn render(w: &World, window: [f32; 4], scale: f32, spp: u32, threads: usize) -> (usize, usize, Vec<f32>) {
    let (nx, ny) = ((window[2] * scale).round() as usize, (window[3] * scale).round() as usize); let next = std::sync::atomic::AtomicUsize::new(0); let rows = std::sync::Mutex::new(vec![0.0f32; nx * ny * 4]);
    std::thread::scope(|s| { for _ in 0..threads { s.spawn(|| loop { let j = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if j >= ny { break; } let mut row = vec![0.0f32; nx * 4];
        for i in 0..nx { let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ ((j * nx + i) as u64 + 1).wrapping_mul(0xD134_2543_DE82_EF95)); for _ in 0..4 { rng.f(); } let mut c = [0.0f32; 4]; for k in 0..spp { let g = (k as f32 + rng.f()) / spp as f32; let q = ((k as f32 * 0.618_034) + rng.f() * 0.1).fract(); let o = [window[0] + (i as f32 + g) / scale, window[1] + (j as f32 + q) / scale, 400.0]; let v = w.trace(o, [0.0, 0.0, -1.0], &mut rng); for a in 0..4 { c[a] += v[a]; } } for a in 0..4 { row[i * 4 + a] = c[a] / spp as f32; } }
        rows.lock().unwrap()[j * nx * 4..(j + 1) * nx * 4].copy_from_slice(&row); }); } });
    (nx, ny, rows.into_inner().unwrap())
}
