// ChronoMultiverse look-dev: a CPU ray tracer for one body of ferrofluid (scratch tool, not repo).
// The surface is z = f(s, d, z): a soft maximum of the pool and every spike, so feet flow into
// each other and into the pool. Black dielectric: colour is only what the surface mirrors
// (Fresnel x studio, up to 4 bounces) plus light from under the thin feet (Beer-Lambert).
// Axes: s along the rail (px), d toward the viewer (px), z along the local rail normal (px).
'use strict';

// ---- rail geometry -------------------------------------------------------------------------
function rail(cx, apexY, half, rise) {
  const R = (half * half + rise * rise) / (2 * rise);
  const cy = apexY + R;
  return {
    cx, apexY, half, rise, R, cy,
    ytop: (x) => cy - Math.sqrt(R * R - (x - cx) * (x - cx)),
    s: (x) => cx + R * Math.asin((x - cx) / R),          // arc length for a frame x
  };
}

// Deterministic hash noise in -1..1 for spike i of row j.
function hash(i, j, k) {
  let h = Math.imul(i + 101, 374761393) ^ Math.imul(j + 17, 668265263) ^ Math.imul(k + 5, 2147483647);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  h ^= h >>> 16;
  return ((h >>> 0) / 4294967295) * 2 - 1;
}

// ---- the liquid ----------------------------------------------------------------------------
// spikes: [{s, d, h, a, b, sc, ls, ld}] (height, far slope, extra tip slope, its scale, leans)
// pool: {s0, s1, w, hp, ca} (ends, half width, depth, tan of the contact angle) or dome.
class Liquid {
  constructor(o) {
    this.k = o.k ?? 6;
    this.rho = o.rho ?? 1.0;
    this.pool = o.pool || null;
    this.dome = o.dome || null;
    this.sp = o.spikes;
    this.zmax = 4;
    for (const p of this.sp) {
      this.zmax = Math.max(this.zmax, p.h + 3);
      const far = (p.h + 22 - p.b * p.sc * 0.8) / p.a;       // where the spike falls 22 px under the pool
      p.r2 = Math.pow(Math.max(p.sc * 1.5, far), 2);
      p.c0 = p.a * this.rho + p.b * p.sc * (1 - Math.exp(-this.rho / p.sc));
    }
    this.lip = 1;
    for (const p of this.sp) this.lip = Math.max(this.lip, Math.hypot(1, p.a + p.b) * (1 + Math.hypot(p.ls, p.ld) * 0.5));
    // buckets along s
    this.cell = o.cell ?? 24;
    this.reach = o.reach ?? 64;
    this.s0 = Infinity; this.s1 = -Infinity;
    for (const p of this.sp) { this.s0 = Math.min(this.s0, p.s); this.s1 = Math.max(this.s1, p.s); }
    if (this.pool) { this.s0 = Math.min(this.s0, this.pool.s0); this.s1 = Math.max(this.s1, this.pool.s1); }
    if (this.dome) { this.s0 = Math.min(this.s0, this.dome.s - this.dome.w); this.s1 = Math.max(this.s1, this.dome.s + this.dome.w); }
    this.s0 -= 90; this.s1 += 90;
    const n = Math.ceil((this.s1 - this.s0) / this.cell) + 1;
    this.bk = Array.from({ length: n }, () => []);
    this.sp.forEach((p) => {
      const lean = Math.abs(p.ls) * p.h;
      const a = Math.max(0, Math.floor((p.s - this.reach - lean - this.s0) / this.cell));
      const b = Math.min(n - 1, Math.floor((p.s + this.reach + lean - this.s0) / this.cell));
      for (let i = a; i <= b; i++) this.bk[i].push(p);
    });
    this.dmin = o.dmin; this.dmax = o.dmax;
  }

  // Distance inside the pool's outline (stadium with rounded ends), and the pool's height.
  inside(s, d) {
    if (this.pool) {
      const P = this.pool, r = P.w;
      const re = P.re ?? r;                      // end radius along s
      const cs = Math.min(Math.max(s, P.s0 + re), P.s1 - re);
      const u = (s - cs) / re, v = d / r;
      return (1 - Math.hypot(u, v)) * Math.min(r, re);
    }
    const D = this.dome;
    return (1 - Math.hypot((s - D.s) / D.w, (d - D.d) / D.wd)) * D.wd;
  }

  f(s, d, z) {
    const q = this.inside(s, d);
    if (q <= 0) return -4;                       // bare rail
    const k = this.k;
    let base;
    if (this.pool) base = this.pool.hp * (1 - Math.exp(-q * this.pool.ca / this.pool.hp));
    else {
      const D = this.dome, t = Math.min(1, Math.max(0, 1 - q / D.wd));
      base = D.hp * Math.sqrt(Math.max(0, 1 - t * t));
    }
    let acc = Math.exp(base / k);
    const bi = Math.floor((s - this.s0) / this.cell);
    if (bi >= 0 && bi < this.bk.length) {
      const L = this.bk[bi];
      const rho2 = this.rho * this.rho;
      for (let i = 0; i < L.length; i++) {
        const p = L[i];
        const x = s - p.s - p.ls * z, y = d - p.d - p.ld * z;
        const r2 = x * x + y * y;
        if (r2 > p.r2) continue;                   // too far to matter
        const r = Math.sqrt(r2 + rho2);
        const v = p.h - (p.a * r + p.b * p.sc * (1 - Math.exp(-r / p.sc)) - p.c0);
        if (v > -20) acc += Math.exp(v / k);
      }
    }
    const e = 1 - Math.exp(-q / 7);
    return k * Math.log(acc) * e;
  }

  // Marches from (s,d,z) along (us,ud,uz); returns t of the hit or -1.
  hit(s, d, z, us, ud, uz, tmax, eps) {
    let t = 0;
    const inv = 0.92 / this.lip;
    for (let i = 0; i < 220; i++) {
      const cs = s + us * t, cd = d + ud * t, cz = z + uz * t;
      if (cz > this.zmax && uz >= 0) return -1;
      if (cd < this.dmin || cd > this.dmax || cs < this.s0 || cs > this.s1) {
        if ((cd < this.dmin && ud <= 0) || (cd > this.dmax && ud >= 0) || (cs < this.s0 && us <= 0) || (cs > this.s1 && us >= 0)) return -1;
      }
      if (cz < 0) return -2;                      // the rail's own face
      if (cz > this.zmax) { t += Math.max((this.zmax - cz) / (uz - 1e-9), 0.05); continue; }
      const g = cz - this.f(cs, cd, cz);
      if (g < eps) return t;
      t += Math.max(g * inv, eps * 0.5);
      if (t > tmax) return -1;
    }
    return t;
  }

  normal(s, d, z, out) {
    const h = 0.12;
    const g = (a, b, c) => c - this.f(a, b, c);
    const x = g(s + h, d, z) - g(s - h, d, z);
    const y = g(s, d + h, z) - g(s, d - h, z);
    const w = g(s, d, z + h) - g(s, d, z - h);
    const l = Math.hypot(x, y, w) || 1;
    out[0] = x / l; out[1] = y / l; out[2] = w / l;
  }
}

// ---- the studio ----------------------------------------------------------------------------
// Panels are rectangles on the unit sphere: centre (az, el), half sizes (deg), roll, colour, radiance.
// az 0 = toward the viewer, +90 = right, -90 = left, 180 = behind the crown. el up.
function panel(o) {
  const a = (o.az * Math.PI) / 180, e = (o.el * Math.PI) / 180, r = ((o.roll || 0) * Math.PI) / 180;
  const c = [Math.sin(a) * Math.cos(e), Math.sin(e), Math.cos(a) * Math.cos(e)];
  let u = [Math.cos(a), 0, -Math.sin(a)];
  let v = [-Math.sin(a) * Math.sin(e), Math.cos(e), -Math.cos(a) * Math.sin(e)];
  const cr = Math.cos(r), sr = Math.sin(r);
  const u2 = u.map((x, i) => x * cr + v[i] * sr), v2 = v.map((x, i) => x * cr - u[i] * sr);
  return { c, u: u2, v: v2, tu: Math.tan((o.hw * Math.PI) / 180), tv: Math.tan((o.hh * Math.PI) / 180), col: o.col, L: o.L, soft: o.soft ?? 0.04, fall: o.fall ?? 0.35 };
}
function smooth(a, b, x) { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); }

class Studio {
  constructor(o) {
    this.panels = o.panels.map(panel);
    this.amb = o.amb || [0, 0, 0];
    this.back = o.back || null;                   // {L, col, el0, el1}: low band behind the crown
  }
  // world direction: X right, Y up, Z toward the viewer
  look(x, y, z, out) {
    let r = this.amb[0], g = this.amb[1], b = this.amb[2];
    // the ambient is a faint overhead gradient
    const up = Math.max(0, y); r *= 0.4 + 0.6 * up; g *= 0.4 + 0.6 * up; b *= 0.4 + 0.6 * up;
    for (const p of this.panels) {
      const c = x * p.c[0] + y * p.c[1] + z * p.c[2];
      if (c <= 0.02) continue;
      const u = (x * p.u[0] + y * p.u[1] + z * p.u[2]) / c / p.tu;
      const v = (x * p.v[0] + y * p.v[1] + z * p.v[2]) / c / p.tv;
      const au = Math.abs(u), av = Math.abs(v);
      if (au >= 1 || av >= 1) continue;
      const m = (1 - smooth(1 - p.soft, 1, au)) * (1 - smooth(1 - p.soft, 1, av));
      const w = p.L * m * (1 - p.fall * (u * u + v * v) * 0.5);
      r += p.col[0] * w; g += p.col[1] * w; b += p.col[2] * w;
    }
    if (this.back && z < 0) {
      const el = Math.asin(Math.max(-1, Math.min(1, y))) * 57.29578;
      const m = smooth(this.back.el1, this.back.el0, el) * smooth(-4, 2, el) * smooth(0, 0.35, -z);
      const w = this.back.L * m;
      r += this.back.col[0] * w; g += this.back.col[1] * w; b += this.back.col[2] * w;
    }
    out[0] = r; out[1] = g; out[2] = b;
  }
}

// ---- shading -------------------------------------------------------------------------------
const TMP = new Float64Array(3);
// Traces one ray in local space; th = local rail angle (rad). Adds radiance to out.
function shade(L, st, o, s, d, z, us, ud, uz, th, depth, w, out) {
  const n = [0, 0, 0];
  L.normal(s, d, z, n);
  let c = -(us * n[0] + ud * n[1] + uz * n[2]);
  if (c < 0) c = 0;
  const F0 = o.f0;
  const F = F0 + (1 - F0) * Math.pow(1 - c, 5);
  const rs = us + 2 * c * n[0], rd = ud + 2 * c * n[1], rz = uz + 2 * c * n[2];
  // light through the thin feet
  if (o.under) {
    const L0 = o.under(s) * Math.exp(-Math.max(0, z) / o.lam) * (1 - F) * w;
    if (L0 > 0) { out[0] += o.ucol[0] * L0; out[1] += o.ucol[1] * L0; out[2] += o.ucol[2] * L0; }
  }
  const e = 0.12;
  const os = s + n[0] * e, od = d + n[1] * e, oz = z + n[2] * e;
  const t = depth < o.bounces ? L.hit(os, od, oz, rs, rd, rz, 1600, 0.03) : -1;
  if (t >= 0) { shade(L, st, o, os + rs * t, od + rd * t, oz + rz * t, rs, rd, rz, th, depth + 1, w * F, out); return; }
  if (t === -2) {
    // the steel under and round the pool: a dim brushed face
    out[0] += w * F * o.steel[0]; out[1] += w * F * o.steel[1]; out[2] += w * F * o.steel[2];
    return;
  }
  const ct = Math.cos(th), sn = Math.sin(th);
  st.look(ct * rs + sn * rz, -sn * rs + ct * rz, rd, TMP);
  out[0] += w * F * TMP[0]; out[1] += w * F * TMP[1]; out[2] += w * F * TMP[2];
}

module.exports = { rail, hash, Liquid, Studio, shade, smooth };
