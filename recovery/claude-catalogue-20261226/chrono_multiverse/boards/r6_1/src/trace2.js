// Crown + rail tracer, second version: one liquid over several pools, the steel rail with its
// light seam, light from below through the thin feet. Scratch tool for the r6.1 board.
'use strict';
const { Worker, isMainThread, parentPort, workerData } = require('worker_threads');
const { Studio, hash, smooth } = require('./liquid.js');
const GRID = 0.36, PRIMARY = [0.323, 0.686, 1.0], SHIFT = [1.0, 0.102, 0.0137];

function arc(cx, apexY, half, rise) {
  const R = (half * half + rise * rise) / (2 * rise), cy = apexY + R;
  return { cx, apexY, half, rise, R, cy, y: (x) => cy - Math.sqrt(R * R - (x - cx) ** 2), s: (x) => cx + R * Math.asin((x - cx) / R), th: (x) => Math.asin((x - cx) / R) };
}
const VIEWS = {
  cockpit: { arc: arc(1920, 1646, 684, 50), x0: 1236, x9: 2604, l: 1226, r: 2614, el: 9.5, dr: 86, face: 12, h1: 1, tall: 150 },
  hood: { arc: arc(1920, 1651, 790, 24), x0: 1130, x9: 2710, l: 1118, r: 2722, el: 9.5, dr: 86, face: 12, h1: 0.92, tall: 106 },
};
const flat = (y) => arc(1920, y, 1000, 0.01);
Object.assign(VIEWS, {
  ring: { arc: flat(1918), l: 1920 - 156, r: 1920 + 156, el: 8.5, dr: 154, face: 0, bare: true },
  dropF: { arc: flat(1950), l: 2230, r: 2430, el: 16, dr: 38, face: 0, at: [2281, 2379], disc: 36 },
  dropR: { arc: flat(2030), l: 2230, r: 2430, el: 16, dr: 38, face: 0, at: [2281, 2379], disc: 36 },
  ringH: { arc: flat(1886), l: 1920 - 156, r: 1920 + 156, el: 8.5, dr: 154, face: 0, bare: true },
});
const xrpm = (v, rpm) => v.x0 + ((v.x9 - v.x0) * rpm) / 9000;

const LOOK = {
  pitch: 54, rows: 3, jit: 0.045, vary: 0.13, rowdrop: 0.15, sa: 2.35, sb: 0.35, sc: 9, rho: 0.7, k: 7.5, hp: 12, ca: 0.85,
  w: 80, re: 58, splay: 0.42, dlean: 0.10, f0: 0.07, bounces: 4, lam: 12, lead: 0.5,
  studio: { amb: [0.014, 0.015, 0.019], back: { L: 1.6, col: [0.8, 0.9, 1.0], el0: 3, el1: 34 }, panels: [
    { az: -52, el: 44, hw: 23, hh: 34, col: [0.88, 0.915, 1.0], L: 8.8, soft: 0.025, fall: 0.8 },
    { az: 84, el: 30, hw: 4.5, hh: 28, col: PRIMARY, L: 9, soft: 0.25, fall: 0.3 },
    { az: -8, el: 63, hw: 52, hh: 4, col: [1, 1, 1], L: 2.6, soft: 0.4, fall: 0.3 }] },
};

function insideOf(P, s, d) {
  if (P.ring) return P.w - Math.abs(Math.hypot(s - P.s, d - P.d) - P.ring);
  const c = Math.min(Math.max(s, P.s0 + P.re), P.s1 - P.re); return (1 - Math.hypot((s - c) / P.re, (d - (P.d || 0)) / P.w)) * Math.min(P.w, P.re);
}
// the micro-spike ring on the gear's pole piece, and the four slip drops
function ringModel(st) {
  const v = VIEWS.ring, o = { ...LOOK, k: 2.6, rho: 0.4, lam: 7, ...(st.look || {}) }, spikes = [], n = 44, S = 1920;
  for (let i = 0; i < n; i++) { const a = (2 * Math.PI * (i + 0.5 * hash(i, 1, 1) * 0.3)) / n, h = st.h * (1 + 0.22 * hash(i, 2, 2)); spikes.push({ s: S + Math.cos(a) * 141, d: Math.sin(a) * 141, h, a: 2.1, b: 0.5, sc: 2.5, ls: 0, ld: 0 }); }
  return { v, A: v.arc, o, pools: [{ ring: 141, s: S, d: 0, w: 9, s0: S - 152, s1: S + 152, hp: 3.6, ca: 0.8 }], spikes, inside: insideOf, s0: 0, sf: 0, sl: 0 };
}
function dropModel(st) {
  const v = VIEWS['drop' + st.row], o = { ...LOOK, k: 4, rho: 0.6, lam: 8, ...(st.look || {}) }, spikes = [], pools = [], r = 31;
  o.studio = { ...o.studio, panels: [{ az: -62, el: 42, hw: 36, hh: 32, col: [0.90, 0.93, 1.0], L: 8.6, soft: 0.03, fall: 1.0 }, o.studio.panels[1], { az: -25, el: 74, hw: 34, hh: 11, col: [0.94, 0.955, 1.0], L: 7, soft: 0.25, fall: 0.8 }] };
  st.drops.forEach((q, i) => { const c = v.at[i]; pools.push({ s0: c - r, s1: c + r, re: r, w: r, hp: 13, ca: 0.9 }); const m = q.n;
    for (let j = 0; j < m; j++) { const a = m === 1 ? 0 : (2 * Math.PI * j) / m + (m === 2 ? 0.25 : 0.5), R = m === 1 ? 0 : m === 2 ? 12 : 13.5; spikes.push({ s: c + Math.cos(a) * R, d: Math.sin(a) * R, h: q.h * (1 + 0.1 * hash(i, j, 5)), a: 1.75, b: 0.35, sc: 5, ls: 0.16 * Math.cos(a) * (m > 1), ld: 0 }); } });
  return { v, A: v.arc, o, pools, spikes, inside: insideOf, s0: 0, sf: 0, sl: 0 };
}
// state -> pools and spikes on the rail
function model(st) {
  if (st.view === 'ring') return ringModel(st); if (st.row) return dropModel(st);
  const v = VIEWS[st.view || 'cockpit'], A = v.arc, o = { ...LOOK, ...(st.look || {}) };
  const s0 = A.s(v.x0), sf = A.s(xrpm(v, st.rpm)), sl = A.s(xrpm(v, st.limiter)), p = o.pitch, dy = (p * Math.sqrt(3)) / 2;
  const h0 = st.h * v.h1, sl0 = Math.max(0.34, h0 / 98);
  const pools = [{ s0, s1: sf, w: o.w, re: Math.min(o.re, (sf - s0) / 2), hp: o.hp * (0.55 + 0.45 * Math.min(1, h0 / 80)), ca: o.ca }], spikes = [];
  const inside = insideOf; const _unused = (P, s, d) => { const c = Math.min(Math.max(s, P.s0 + P.re), P.s1 - P.re); return (1 - Math.hypot((s - c) / P.re, d / P.w)) * Math.min(P.w, P.re); };
  const n = Math.ceil((sf - s0) / p) + 2;
  for (let j = 0; j < o.rows; j++) for (let i = -1; i < n; i++) {
    const row = j - (o.rows - 1) / 2, s = s0 + p * (0.66 + i + (j % 2 ? 0.5 : 0)) + hash(i, j, 0) * p * o.jit, d = row * dy + hash(i, j, 2) * p * o.jit * 0.6;
    const q = inside(pools[0], s, d); if (q < 9) continue;
    const back = (sf - s) / p, edge = 0.14 + 0.86 * smooth(8, 56, Math.min(s - s0, sf - s)), lead = Math.exp(-(sf - s) / (p * 1.1)), first = Math.exp(-(s - s0) / (p * 1.3));
    let h = h0 * edge * (1 - o.rowdrop * Math.abs(row)) * (1 + o.vary * hash(i, j, 1)) * (1 - 0.12 * first);
    if (st.limit) { const t = Math.abs(s - sl); h *= smooth(34, 120, t); if (t < 40) continue; }
    if (h < 7) continue;
    spikes.push({ s, d, h, a: o.sa * sl0 * (1 + 0.06 * hash(i, j, 3)), b: o.sb * sl0, sc: o.sc, ls: o.splay * (lead * o.lead - first) + 0.035 * hash(i, j, 4), ld: o.dlean * row });
  }
  // the magnet under the limiter mark: one small spike at rest, the tall one at the limiter
  if (st.limit) { pools.push({ s0: sl - 40, s1: sl + 40, w: 52, re: 40, hp: 13, ca: 0.9 }); spikes.push({ s: sl, d: 0, h: v.tall, a: 3.3, b: 0.9, sc: 16, ls: 0, ld: 0 }); }
  else { pools.push({ s0: sl - 23, s1: sl + 23, w: 34, re: 23, hp: 8, ca: 0.8 }); spikes.push({ s: sl, d: 0, h: 34, a: 1.9, b: 0.5, sc: 7, ls: 0, ld: 0 }); }
  return { v, A, o, pools, spikes, inside, s0, sf, sl };
}

class Liquid {
  constructor(M) {
    this.M = M; this.k = M.o.k; this.rho2 = M.o.rho ** 2; this.zmax = 6; this.lip = 1.2;
    for (const p of M.spikes) {
      p.c0 = p.a * M.o.rho + p.b * p.sc * (1 - Math.exp(-M.o.rho / p.sc));
      p.r2 = Math.pow(Math.max(p.sc * 1.5, (p.h + 24 - p.b * p.sc * 0.8) / p.a), 2);
      this.zmax = Math.max(this.zmax, p.h + 3); this.lip = Math.max(this.lip, Math.hypot(1, p.a + p.b) * (1 + 0.5 * Math.hypot(p.ls, p.ld)));
    }
    this.cell = 24; this.b0 = Math.min(...M.pools.map((p) => p.s0)) - 40; const b1 = Math.max(...M.pools.map((p) => p.s1)) + 40;
    this.bk = Array.from({ length: Math.ceil((b1 - this.b0) / this.cell) + 1 }, () => []);
    for (const p of M.spikes) { const r = Math.sqrt(p.r2) + Math.abs(p.ls) * p.h, a = Math.max(0, Math.floor((p.s - r - this.b0) / this.cell)), b = Math.min(this.bk.length - 1, Math.floor((p.s + r - this.b0) / this.cell)); for (let i = a; i <= b; i++) this.bk[i].push(p); }
  }
  f(s, d, z) {
    const k = this.k; let base = -99, e = 0;
    for (const P of this.M.pools) { const q = this.M.inside(P, s, d); if (q > 0) { const b = P.hp * (1 - Math.exp((-q * P.ca) / P.hp)); if (b > base) base = b; e = Math.max(e, 1 - Math.exp(-q / 7)); } }
    if (base < 0) return -4;
    let acc = Math.exp(base / k); const L = this.bk[Math.floor((s - this.b0) / this.cell)];
    if (L) for (let i = 0; i < L.length; i++) {
      const p = L[i], x = s - p.s - p.ls * z, y = d - p.d - p.ld * z, r2 = x * x + y * y; if (r2 > p.r2) continue;
      const r = Math.sqrt(r2 + this.rho2), t = p.h - (p.a * r + p.b * p.sc * (1 - Math.exp(-r / p.sc)) - p.c0); if (t > -22) acc += Math.exp(t / k);
    }
    return k * Math.log(acc) * e;
  }
  solve(s, d) {
    let z = this.f(s, d, 0); if (z <= -3.9) return -4;
    for (let i = 0; i < 5; i++) { const a = this.f(s, d, z), b = this.f(s, d, z + 0.25), n = z - (z - a) / Math.max(0.25, 1 - (b - a) / 0.25); if (Math.abs(n - z) < 0.004) return n; z = n; }
    return z;
  }
}

class Tracer {
  constructor(st, meta, buf) {
    this.M = model(st); this.L = new Liquid(this.M); this.st = st; Object.assign(this, meta); this.z = new Float32Array(buf);
    const sg = st.sg ?? 1, so = this.M.o.studio; this.studio = new Studio({ ...so, back: { ...so.back, L: so.back.L * sg }, panels: so.panels.map((q) => ({ ...q, L: q.L * sg })) }); this.clamp = st.clamp ?? 1.4; this.lean = Math.tan(((st.lean || 0) * Math.PI) / 180); this.lip = this.L.lip * (1 + Math.abs(this.lean)); this.zm = this.L.zmax;
    const v = this.M.v, e = (v.el * Math.PI) / 180; this.ce = Math.cos(e); this.se = Math.sin(e); this.T = [0, 0, 0]; this.kind = 0;
    const X = (x) => this.M.A.s(x); this.rs0 = X(v.l); this.rs1 = X(v.r);
    const m = st.seam; this.lit = m ? { a: X(m.x0), b: X(m.x1), L: m.level, col: m.col === 'shift' ? SHIFT : PRIMARY, under: m.under ?? 1 } : null;
  }
  at(s, d) {
    let u = (s - this.g0) / GRID, v = (d - this.d0) / GRID; if (u < 0 || v < 0 || u >= this.nu - 1 || v >= this.nv - 1) return -4;
    const i = u | 0, j = v | 0, q = j * this.nu + i, z = this.z; u -= i; v -= j;
    return (z[q] * (1 - u) + z[q + 1] * u) * (1 - v) + (z[q + this.nu] * (1 - u) + z[q + this.nu + 1] * u) * v;
  }
  hit(s, d, z, us, ud, uz) {
    let t = 0; const inv = 0.9 / this.lip, dr = this.M.v.dr;
    for (let i = 0; i < 420; i++) {
      const cz = z + uz * t;
      if (cz > this.zm) { if (uz >= -1e-6) { this.kind = 0; return -1; } t += (this.zm - cz) / uz + 0.01; continue; }
      const cs = s + us * t, cd = d + ud * t;
      if (cz <= 0) { this.kind = this.plane(cs, cd) ? 2 : 0; return t; }
      if ((cd < -dr && ud <= 0) || (cd > dr && ud >= 0) || (cs < this.rs0 - 80 && us <= 0) || (cs > this.rs1 + 80 && us >= 0)) { this.kind = 0; return -1; }
      const g = cz - this.at(cs - this.lean * cz, cd); if (g < 0.05) { this.kind = 1; return t; }
      t += Math.max(g * inv, 0.05);
    }
    this.kind = 0; return -1;
  }
  plane(s, d) {
    const v = this.M.v; if (v.bare) return false; if (v.disc) return v.at.some((c) => Math.hypot(s - c, d) <= v.disc);
    return Math.abs(d) <= v.dr && s >= this.rs0 && s <= this.rs1;
  }
  seam(s) { const m = this.lit; if (!m) return 0; return m.L * smooth(m.a - 3, m.a + 3, s) * (1 - smooth(m.b - 3, m.b + 3, s)); }
  // light arriving from direction u at a surface point
  sky(th, us, ud, uz, w, out, cut) {
    const c = Math.cos(th), n = Math.sin(th), T = this.T; this.studio.look(c * us + n * uz, -n * us + c * uz, ud, T);
    out[0] += w * cut * T[0]; out[1] += w * cut * T[1]; out[2] += w * cut * T[2];
  }
  liquid(s, d, z, us, ud, uz, th, depth, w, out) {
    const h = GRID, k = this.lean, a = s - k * z, gs = (this.at(a + h, d) - this.at(a - h, d)) / (2 * h), gd = (this.at(a, d + h) - this.at(a, d - h)) / (2 * h);
    let x = -gs, y = -gd, q = 1 + gs * k; const l = Math.hypot(x, y, q) || 1; x /= l; y /= l; q /= l;
    let c = -(us * x + ud * y + uz * q); if (c < 0) c = 0;
    const o = this.M.o, rest = this.M.sl && !this.st.limit ? 0.36 + 0.64 * smooth(24, 30, Math.abs(s - this.M.sl)) : 1, fr = (o.f0 + (1 - o.f0) * (1 - c) ** 5) * (depth === 0 ? rest : 1);
    const sm = this.seam(s); if (sm > 0) { const e = sm * this.lit.under * Math.exp(-Math.max(0, z) / o.lam) * (0.25 + 0.75 * c) * w; for (let i = 0; i < 3; i++) out[i] += this.lit.col[i] * e; }
    this.ray(s + x * 0.25, d + y * 0.25, z + q * 0.25, us + 2 * c * x, ud + 2 * c * y, uz + 2 * c * q, th, depth + 1, w * fr, out, 1);
  }
  ray(s, d, z, us, ud, uz, th, depth, w, out, cut) {
    if (depth > this.M.o.bounces || w < 0.002) { this.sky(th, us, ud, uz, w, out, cut); return; }
    const t = this.hit(s, d, z, us, ud, uz), k = this.kind;
    if (k === 0) { this.sky(th, us, ud, uz, w, out, cut); return; }
    const cs = s + us * t, cd = d + ud * t; if (k === 1) { this.liquid(cs, cd, z + uz * t, us, ud, uz, th, depth, w, out); return; }
    this.steel(cs, cd, us, ud, uz, th, depth, w, out);
  }
  // lapped steel top face: a dim mirror, so the liquid stands on its own reflection
  steel(s, d, us, ud, uz, th, depth, w, out) {
    const c = Math.min(1, -uz), fr = 0.09 + 0.42 * (1 - c) ** 5, g = 0.0045 + 0.0012 * hash(Math.floor(d * 1.3), 3, 9) + (this.M.v.disc ? 0 : 0.10) * Math.exp(-(((d + 85.2) / 1.6) ** 2));
    for (let i = 0; i < 3; i++) out[i] += w * g; const sm = this.seam(s); if (sm > 0) for (let i = 0; i < 3; i++) out[i] += w * this.lit.col[i] * sm * 0.10 * smooth(30, 86, d);
    this.ray(s, d, 0.02, us, ud, -uz, th, depth + 1, w * fr, out, 0.045 * (1 - 0.72 * smooth(-60, 80, d)));
  }
  // the rail's front face; z from 0 (top edge) to -face; returns emission share for the bloom
  face(s, z, out) {
    const H = this.M.v.face, t = -z / H, lat = 0.75 + 0.35 * Math.cos((s - 1500) / 620), nz = 1 + 0.10 * hash(Math.floor(-z * 2), 7, 1);
    let L = (0.030 - 0.018 * t) * lat * nz; L += 0.13 * lat * Math.exp(-(((z + 0.9) / 0.75) ** 2)) + 0.035 * lat * Math.exp(-(((z + H - 0.9) / 0.7) ** 2));
    const a = -4.2, b = -8.4, slot = smooth(a + 0.35, a - 0.35, z) * smooth(b - 0.35, b + 0.35, z); L = L * (1 - slot) + 0.0016 * slot + 0.045 * lat * Math.exp(-(((z - b + 0.5) / 0.55) ** 2));
    const g = [0.96, 0.98, 1.03]; for (let i = 0; i < 3; i++) out[i] += L * g[i];
    const sm = this.seam(s); if (sm <= 0) return 0; const m = (a + b) / 2, prof = Math.exp(-(((z - m) / 1.35) ** 2));
    for (let i = 0; i < 3; i++) out[i] += slot * sm * (this.lit.col[i] * 1.0 + prof * 0.55) ; return slot * sm;
  }
}

if (!isMainThread && workerData && workerData.t2) {
  const R = new Tracer(workerData.st, workerData.meta, workerData.buf), A = R.M.A, dr = R.M.v.dr, H = R.M.v.face;
  parentPort.on('message', (m) => {
    if (m.kind === 'grid') { for (let j = m.a; j < m.b; j++) for (let i = 0; i < R.nu; i++) R.z[j * R.nu + i] = R.L.solve(R.g0 + i * GRID, R.d0 + j * GRID); parentPort.postMessage({}); return; }
    const { x0, y0, w, h, ss } = m, buf = new Float32Array(w * h * 5), acc = [0, 0, 0];
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      let r = 0, g = 0, b = 0, a = 0, em = 0;
      for (let j = 0; j < ss; j++) for (let i = 0; i < ss; i++) {
        const px = x0 + (x + (i + 0.5) / ss) / m.scale, py = y0 + (y + (j + 0.5) / ss) / m.scale, dx = px - A.cx, dq = A.cy - py, th = Math.atan2(dx, dq), s = A.cx + A.R * th, n = Math.hypot(dx, dq) - A.R;
        const z0 = (n + dr * R.se) / R.ce; if (s < R.rs0 - 60 || s > R.rs1 + 60 || z0 < -H || z0 > R.zm + 2 * dr * R.se) continue;
        acc[0] = acc[1] = acc[2] = 0;
        if (z0 < 0) { if (s < R.rs0 || s > R.rs1) continue; em += R.face(s, z0, acc); a++; }
        else { const t = R.hit(s, dr, z0, 0, -R.ce, -R.se), k = R.kind; if (k === 0) continue; a++; const cd = dr - R.ce * t; if (k === 1) R.liquid(s, cd, z0 - R.se * t, 0, -R.ce, -R.se, th, 0, 1, acc); else R.steel(s, cd, 0, -R.ce, -R.se, th, 0, 1, acc); }
        { const lu = 0.2126 * acc[0] + 0.7152 * acc[1] + 0.0722 * acc[2], cl = R.clamp, kk = lu > cl * 0.8 ? (cl * 0.8 + cl * 0.2 * (1 - Math.exp(-(lu - cl * 0.8) / (cl * 0.2)))) / lu : 1; r += Math.min(acc[0] * kk, 1.4); g += Math.min(acc[1] * kk, 1.4); b += Math.min(acc[2] * kk, 1.4); }
      }
      const n = ss * ss, q = (y * w + x) * 5; buf[q] = r / n; buf[q + 1] = g / n; buf[q + 2] = b / n; buf[q + 3] = a / n; buf[q + 4] = em / n;
    }
    parentPort.postMessage({ id: m.id, buf }, [buf.buffer]);
  });
}

// returns {w,h,px: premultiplied linear RGBA + emission, M}
async function trace(st, rect, ss = 3, scale = 1, nw = 6) {
  const M = model(st), a = M.A.s(Math.max(rect.x, M.v.l)) - 110, b = M.A.s(Math.min(rect.x + rect.w, M.v.r)) + 110, dr = M.v.dr;
  const meta = { g0: a, d0: -dr - 1, nu: Math.ceil((b - a) / GRID) + 1, nv: Math.ceil((2 * dr + 2) / GRID) + 1 }, buf = new SharedArrayBuffer(meta.nu * meta.nv * 4);
  const ws = Array.from({ length: nw }, () => new Worker(__filename, { workerData: { t2: 1, st, meta, buf } }));
  const run = (jobs, on) => new Promise((res, rej) => { let left = jobs.length; for (const w of ws) { w.removeAllListeners('message'); w.removeAllListeners('error'); w.on('error', rej); const nx = () => { const j = jobs.shift(); if (j) w.postMessage(j); }; w.on('message', (m) => { on(m); if (--left === 0) res(); else nx(); }); nx(); } });
  const gj = []; for (let j = 0; j < meta.nv; j += 16) gj.push({ kind: 'grid', a: j, b: Math.min(meta.nv, j + 16) }); await run(gj, () => {});
  const W = Math.round(rect.w * scale), H = Math.round(rect.h * scale), px = new Float32Array(W * H * 5), jobs = [];
  for (let x = 0, id = 0; x < W; x += 40, id++) jobs.push({ id, x0: rect.x + x / scale, y0: rect.y, w: Math.min(40, W - x), h: H, ss, scale });
  const list = jobs.slice(); await run(jobs, (m) => { const j = list[m.id]; for (let y = 0; y < H; y++) px.set(m.buf.subarray(y * j.w * 5, (y + 1) * j.w * 5), (y * W + m.id * 40) * 5); });
  ws.forEach((w) => w.terminate()); return { w: W, h: H, px, M };
}
module.exports = { trace, model, VIEWS, xrpm, arc, PRIMARY, SHIFT, LOOK };

if (isMainThread && require.main === module) {
  const png = require('./png.js'), fs = require('fs'), [stj, out, x, y, w, h, ss = '3', scale = '1'] = process.argv.slice(2), t0 = Date.now();
  trace(JSON.parse(stj), { x: +x, y: +y, w: +w, h: +h }, +ss, +scale).then((r) => {
    const f = new Float32Array(r.w * r.h * 4); for (let i = 0; i < r.w * r.h; i++) { for (let c = 0; c < 4; c++) f[i * 4 + c] = r.px[i * 5 + c]; }
    fs.writeFileSync(out, png.encodeLinear(r.w, r.h, f)); console.log(out, r.w + 'x' + r.h, ((Date.now() - t0) / 1000).toFixed(1) + ' s', r.M.spikes.length, 'spikes');
  }).catch((e) => { console.error(e); process.exit(1); });
}
