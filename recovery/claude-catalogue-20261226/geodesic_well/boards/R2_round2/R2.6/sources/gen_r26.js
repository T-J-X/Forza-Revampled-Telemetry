// GeodesicWell board R2.6: full 3840x2160 SVG frames. Ring, lens and ball are traced (hw.js), everything the kit draws live is vector.
// usage: node gen_r26.js OUTDIR [regex of frame names]      env SPP (samples), THREADS
const fs = require('fs'), path = require('path'), HW = require('./hw.js'), VIEWS = require('./views.js');
const OUT = process.argv[2] || 'out', ONLY = process.argv[3] ? new RegExp(process.argv[3]) : /./, SPP = +(process.env.SPP || 256); fs.mkdirSync(OUT, { recursive: true });
const INK = '#F4F7FB', PRIMARY = '#539BFF', CAUTION = '#FFB020', WARN = '#FF2D3A', GREY = '#78797B', GREY_H = '#949597';
const lin = HW.lin, mix3 = (a, b, k) => a.map((x, i) => x + (b[i] - x) * k), mul = (a, k) => a.map((x) => x * k), add = (a, b) => a.map((x, i) => x + b[i]);
const hex = (c) => '#' + c.map((x) => Math.round(255 * Math.min(1, HW.enc(Math.max(0, x)))).toString(16).padStart(2, '0')).join('');
const ss = (a, b, x) => { const t = Math.max(0, Math.min(1, (x - a) / (b - a))); return t * t * (3 - 2 * t); }, clamp = (x, a = 0, b = 1) => Math.max(a, Math.min(b, x));
const f1 = (n) => (Math.round(n * 10) / 10).toString(), pts = (a) => a.map((p) => f1(p[0]) + ',' + f1(p[1])).join(' ');
const P0 = lin(PRIMARY), W0 = lin(WARN), A0 = lin(CAUTION), WHITE = [1, 1, 1];
const CAR = { idle: 900, lim: 9000, shift: 8730 };
const REST = { gear: '4', boost: 8.4, lap: '1:42.6', flow: 0, beta: 0 };
const STATES = [
  { id: 'R_rest_idle', rpm: 900, gear: 'N', mph: 0, glat: 0, glong: 0, boost: 0, lap: '', free: 1, flow: 0 },
  { id: 'A_rest_cruise', rpm: 5200, gear: '4', mph: 118, glat: 0.18, glong: 0.08, boost: 8.4, lap: '1:42.6', flow: 0, beta: 1 },
  { id: 'B_buildup', rpm: 8150, gear: '4', mph: 131, glat: 0.05, glong: 0.42, boost: 21.7, lap: '1:42.9', flow: 0.3 },
  { id: 'C_shift_steady', rpm: 8760, gear: '4', mph: 136, glat: 0.05, glong: 0.4, boost: 22.0, lap: '1:42.9', flow: 0.45 },
  { id: 'D1_limiter_on', rpm: 8900, gear: '4', mph: 138, glat: 0.04, glong: 0.38, boost: 22.1, lap: '1:43.0', flow: 0.5, strobe: 1 },
  { id: 'D2_limiter_off', rpm: 8900, gear: '4', mph: 138, glat: 0.04, glong: 0.38, boost: 22.1, lap: '1:43.0', flow: 0.5, strobe: 0 },
  { id: 'E_braking', rpm: 4300, gear: '3', mph: 74, glat: 0, glong: -1.2, boost: 0, lap: '1:43.1', flow: 0.7 },
  { id: 'F_grip_tear', rpm: 7100, gear: '3', mph: 82, glat: -0.96, glong: -0.3, boost: 14.2, lap: '1:43.4', flow: 0.2, beta: 27, tear: { side: 1, len: 0.85 } },
  { id: 'H_hairpin', rpm: 6200, gear: '2', mph: 35, glat: 1.1, glong: 0.1, boost: 9.6, lap: '1:44.0', flow: 0.3, beta: 3 },
  { id: 'I_corner_100', rpm: 7000, gear: '4', mph: 100, glat: -1.2, glong: 0.05, boost: 15.3, lap: '1:44.4', flow: 0.6, beta: -2 },
  { id: 'J_launch', rpm: 7000, gear: '2', mph: 41, glat: 0.05, glong: 1.1, boost: 23.4, lap: '0:03.2', lapNo: 1, flow: 0.4 },
  { id: 'K_shift_165g', rpm: 8760, gear: '3', mph: 104, glat: 1.65, glong: 0, boost: 21.4, lap: '1:44.8', flow: 0.45, beta: 3 },
  { id: 'L_braking_165g', rpm: 6900, gear: '3', mph: 96, glat: 0, glong: -1.65, boost: 0, lap: '1:45.0', flow: 0.2 },
  { id: 'M_top_gear', rpm: 8760, gear: '8', mph: 197, glat: 0.02, glong: 0.05, boost: 22.3, lap: '1:45.6', flow: 0.35, noCue: 1 },
  { id: 'N_car_4500', rpm: 3300, gear: '3', mph: 62, glat: 0.1, glong: 0.2, boost: 11.0, lap: '1:42.6', flow: 0.2, car: { idle: 700, lim: 4500, shift: 4365 } },
  { id: 'O_car_20000', rpm: 14200, gear: '6', mph: 171, glat: -0.4, glong: 0.2, boost: 0, lap: '1:12.6', flow: 0.2, car: { idle: 4000, lim: 20000, shift: 19400 } },
  { id: 'G1_parallax_rest', rpm: 6000, gear: '5', mph: 67, glat: 0, glong: 0, boost: 12.0, lap: '1:42.6', flow: 0 },
  { id: 'G2_parallax_1g', rpm: 6000, gear: '5', mph: 67, glat: 1.0, glong: 0, boost: 12.0, lap: '1:42.6', flow: 1.25 },
];
// a lit bowl by radius (0 its lowest point, 1 the ring)
const BOWL = { shift: [0.13, 0.25, 0.52, 0.82], limiter: [0.11, 0.22, 0.46, 0.74] }, STOPS = [0, 0.45, 0.8, 1];
const MOVING = [1.5, 2.5];                                        // lines a second: a thread keeps its light up to 1.5, has spread at 2.5
const THROW = 62;                                                 // floor units: how far the ring's light reaches over the sheet

function setup(vn, st) { // everything one frame derives from its state
  const v = VIEWS[vn], car = st.car || CAR, idle = car.idle < 0.5 * car.lim ? car.idle : 0, share = (r) => clamp((r - idle) / (car.lim - idle));
  const onLim = st.rpm >= 0.985 * car.lim, stage = onLim ? 'limiter' : st.noCue ? 'rest' : st.rpm >= car.shift ? 'shift' : st.rpm >= 0.85 * car.shift ? 'build' : 'rest';
  const lit = stage === 'shift' || stage === 'limiter', fr = share(st.rpm), bq = clamp((st.rpm - 0.85 * car.shift) / (0.15 * car.shift)), gather = stage === 'build' ? 0.35 + 0.65 * bq : 0;
  const p = HW.pose(v, st.glat, st.glong), ms = st.mph * 0.44704, rate = (10 * ms) / (ms + 8), b = ((st.beta || 0) * Math.PI) / 180, keepOf = (hz) => 1 - ss(MOVING[0], MOVING[1], hz);
  const keepV = keepOf(rate * Math.abs(Math.cos(b))), keepU = keepOf(rate * Math.abs(Math.sin(b))), gone = 0.55 * (1 - keepV) + 0.45 * (1 - keepU);
  const S = { v, vn, st, car, share, stage, lit, fr, bq, gather, p, keepV, keepU, gone, b };
  if (st.tear) { const d = [st.tear.side * Math.cos(v.rift), Math.sin(v.rift)], W = 118 * st.tear.len, L = 1.35 * v.s * st.tear.len; S.tear = { d, W, L, c: Math.atan2(d[0], -d[1]), g: Math.asin(Math.min(0.95, (W * 1.12) / v.s)) }; }
  S.red = share(car.shift); const step = car.lim > 12000 ? 2000 : car.lim < 6000 ? 500 : 1000, r0 = Math.ceil((idle + 0.03 * (car.lim - idle)) / step) * step, r1 = Math.floor((idle + 0.975 * (car.lim - idle)) / step) * step;
  S.clip = [share(r0) * Math.PI, (step / (car.lim - idle)) * Math.PI, share(r1) * Math.PI].map((x) => +x.toFixed(5));
  S.fill = (th) => { // the tube's radiance
    const t = Math.abs(th) / Math.PI, on = lit ? 1 : clamp((fr - t) * v.s * Math.PI / 2.2 + 0.5), col = stage === 'limiter' ? W0 : P0; if (on <= 0) return t > S.red && t < 0.985 ? mul(W0, 0.30) : [0, 0, 0];
    let c = lit ? mul(col, stage === 'limiter' ? 26 : 22) : mul(mix3(P0, lin('#9BE1FF'), clamp(gather * (1 - (fr - t) / (0.2 + 0.45 * gather)))), 2.1 + 1.5 * gather);
    if (!lit) { const d = (fr - t) * Math.PI * v.s; c = add(c, mul(mix3(P0, WHITE, 0.35), (3.2 + 4 * gather) * Math.exp(-((d - 4) ** 2) / (2 * 7 * 7)))); }
    if (S.tear && Math.sign(th) === Math.sign(S.tear.c)) { const e = Math.min(Math.abs(Math.abs(th - S.tear.c) - S.tear.g)) * v.s, k = Math.exp(-(e * e) / (2 * 24 * 24)); c = add(mul(c, 1 - k), mul(A0, 5.5 * k)); }
    return mul(c, on);
  };
  const box = [1e9, 1e9, -1e9, -1e9], grow = ([x, y], m) => { box[0] = Math.min(box[0], x - m); box[1] = Math.min(box[1], y - m); box[2] = Math.max(box[2], x + m); box[3] = Math.max(box[3], y + m); };
  for (let i = 0; i < 90; i++) for (const r of [-v.hoop[1] - 1, v.hoop[0] + 1]) for (const up of [-6, 20]) grow(HW.toScreen(v, HW.hoop(v, p, (i * Math.PI) / 45, r, up)), 3);
  grow(HW.toScreen(v, HW.hoop(v, p, Math.PI, 0, 22 * v.jewelU / 33)), 5); grow(HW.toScreen(v, [p.lx0, p.low + p.R, p.lz0]), (v.f * p.R) / p.lz0 + 4);
  const x0 = Math.floor(box[0]), y0 = Math.floor(box[1]), phase = [0, (st.flow * v.cell) % v.cell];
  S.win = [x0, y0, Math.ceil(box[2]) - x0, Math.ceil(box[3]) - y0]; S.phase = phase;
  const cup = lit ? mul(stage === 'limiter' ? W0 : P0, 1.0) : [0, 0, 0], jw = stage === 'limiter' ? (st.strobe ? 14 : 0.34) : 0;
  S.job = (zoom = 1, win = S.win, spp = SPP) => ({ v, p, o: { win, zoom, spp, fill: S.fill, cup, cupk: BOWL[lit ? stage : 'shift'].map((x) => +(x * (0.35 + 0.65 * gone)).toFixed(3)), jewel: jw, gap: S.tear ? [S.tear.c, S.tear.g] : null, clip: S.clip, line: +(0.05 * (0.35 + 0.65 * (1 - gone))).toFixed(4), phase, thread: THROW } });
  return S;
}

function frame(S, raw, opt = {}) {
  const { v, st, stage, lit, fr, gather, p, keepV, keepU, gone, tear } = S, [ax, ay] = v.anchor, [ex, ey, ew, eh] = v.env, EX = ax + ex, EY = ay + ey, out = [], add2 = [], push = (s) => out.push(s), wcX = p.wx, wcZ = v.Zc + p.wz;
  const Pt = (X, Z, up = 0) => HW.toScreen(v, [X, HW.sheet(v, p, X, Z) + up, Z]), glow = stage === 'limiter' ? WARN : PRIMARY, G0 = stage === 'limiter' ? W0 : P0;
  push(`<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="3840" height="2160" viewBox="0 0 3840 2160"><defs>`);
  for (const [n, s] of [['g3', 2.5], ['g6', 6], ['g16', 16], ['g40', 30]]) push(`<filter id="${n}" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="${s}"/></filter>`);
  push(`<radialGradient id="pool"><stop offset="0" stop-color="#000" stop-opacity="0.86"/><stop offset="0.5" stop-color="#000" stop-opacity="0.72"/><stop offset="1" stop-color="#000" stop-opacity="0"/></radialGradient>`);
  push(`<clipPath id="env"><rect x="${EX}" y="${EY}" width="${ew}" height="${eh}"/></clipPath><linearGradient id="topFade" gradientUnits="userSpaceOnUse" x1="0" y1="${EY}" x2="0" y2="${EY + 44}"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset="0.4" stop-color="#fff" stop-opacity="0.35"/><stop offset="1" stop-color="#fff" stop-opacity="1"/></linearGradient><mask id="underTop" maskUnits="userSpaceOnUse" x="${EX}" y="${EY}" width="${ew}" height="${eh}"><rect x="${EX}" y="${EY}" width="${ew}" height="${eh}" fill="url(#topFade)"/></mask>`);
  // the ball keeps the light off the sheet round its foot: 1 / (1 + (r/R)^2)^1.5
  const foot = Pt(p.lx0, p.lz0), Rpx = (v.f * p.R) / p.lz0, tilt = (v.h - p.low) / Math.hypot(v.h - p.low, p.lz0);
  push(`<radialGradient id="foot">` + Array.from({ length: 13 }, (_, i) => { const r = (i / 12) * 4.2; return `<stop offset="${(i / 12).toFixed(3)}" stop-color="#000" stop-opacity="${((1 / Math.pow(1 + r * r, 1.5)) * (1 - ss(3, 4.2, r))).toFixed(3)}"/>`; }).join('') + `</radialGradient>`);
  const ySide = v.H + (v.f * v.h) / v.Zc + 8, gw = (v.gearCap / 0.7) * 0.46;
  const pools = [[1920, v.gearY - v.gearCap * 0.5, gw * 1.1, v.gearCap * 0.8], [1920, v.speedY - v.speedCap * 0.5, v.speedCap * (v.compact ? 3.1 : 2.9), v.speedCap * 0.95], ...(v.compact ? [] : [[1920 - v.metricDx - 80, ySide + 2, 210, 110], [1920 + v.metricDx + 80, ySide + 2, 210, 110]])];
  push(`<mask id="part" maskUnits="userSpaceOnUse" x="0" y="0" width="3840" height="2160"><rect width="3840" height="2160" fill="#fff"/>` + pools.map(([x, y, a, b]) => `<ellipse cx="${f1(x)}" cy="${f1(y)}" rx="${f1(a)}" ry="${f1(b)}" fill="url(#pool)"/>`).join('') + `<ellipse cx="${f1(foot[0])}" cy="${f1(foot[1])}" rx="${f1(Rpx * 4.2)}" ry="${f1(Rpx * 4.2 * tilt)}" fill="url(#foot)"/></mask></defs>`);
  push(`<rect width="3840" height="2160" fill="${opt.daylight ? '#B9BEC4' : '#000'}"/><g clip-path="url(#env)">` + (opt.daylight ? `<rect x="${EX}" y="${EY}" width="${ew}" height="${eh}" fill="#B9BEC4"/>` + ground(v, p, st) : ''));

  // ---- the sheet ----
  const Znear = (v.f * v.h) / (EY + eh - v.H), Zfar = v.Zc + v.reach, yFar = v.H + (v.f * v.h) / Zfar, yMid = v.H + (v.f * v.h) / v.Zc, cell = v.cell;
  const edge = (x, y) => { let s; if (v.compact) { const qx = Math.max(0, Math.abs(x - 1920) - (ew / 2 - 150)), qy = Math.max(0, y - (EY + eh - 90)); s = ss(0, 1, 1 - Math.hypot(qx / 150, qy / 90)); } else s = ss(0, 1, Math.min(x - EX, EX + ew - x) / (0.1 * ew)) * ss(0, 1, (EY + eh - y) / (S.vn === 'hood' ? 46 : 64)); const u = Math.min(1, Math.abs(x - 1920) / (0.5 * ew)), top = yFar + (yMid - yFar) * (1 - Math.sqrt(1 - u * u)); return s * ss(0, 1, (y - top) / v.dissolve); };
  // the ring's outline on the screen, for how much of the grey sheet is left beside a lit bowl
  const ring = Array.from({ length: 180 }, (_, i) => HW.toScreen(v, HW.hoop(v, p, (i * Math.PI) / 90))), [cx, cy] = (() => { let A = 0, x = 0, y = 0; const [ox, oy] = ring[0]; for (let i = 0; i < 180; i++) { const a = ring[i], b = ring[(i + 1) % 180], q = (a[0] - ox) * (b[1] - oy) - (b[0] - ox) * (a[1] - oy); A += q; x += (a[0] + b[0] - 2 * ox) * q; y += (a[1] + b[1] - 2 * oy) * q; } return [ox + x / (3 * A), oy + y / (3 * A)]; })();
  let mx = 0, my = 0, mxy = 0; { let A = 0; for (let i = 0; i < 180; i++) { const a = ring[i], b = ring[(i + 1) % 180], x0 = a[0] - cx, y0 = a[1] - cy, x1 = b[0] - cx, y1 = b[1] - cy, q = x0 * y1 - x1 * y0; A += q / 2; mx += ((x0 * x0 + x0 * x1 + x1 * x1) * q) / 12; my += ((y0 * y0 + y0 * y1 + y1 * y1) * q) / 12; mxy += ((x0 * y1 + 2 * x0 * y0 + 2 * x1 * y1 + x1 * y0) * q) / 24; } mx = (4 * mx) / A; my = (4 * my) / A; mxy = (4 * mxy) / A; }
  const det = Math.sqrt(mx * my - mxy * mxy), tr = Math.sqrt(mx + my + 2 * det), M = [(mx + det) / tr, mxy / tr, mxy / tr, (my + det) / tr], K = M[0] * M[3] - M[1] * M[2];
  const bowlQ = (q) => { const x = q[0] - cx, y = q[1] - cy; return Math.hypot((M[3] * x - M[2] * y) / K, (M[0] * y - M[1] * x) / K); };
  const beside = (q) => { if (!lit) return 1; const r = bowlQ(q); return r <= 1 ? 0 : ss(0, 1, (Math.hypot(q[0] - cx, q[1] - cy) * (1 - 1 / r)) / 56); };
  // the rift: u along it from the ring, w across, hw its half width
  const rift = (X, Z) => { const x = X - wcX - tear.d[0] * v.s, z = Z - wcZ - tear.d[1] * v.s, u = x * tear.d[0] + z * tear.d[1], w = -x * tear.d[1] + z * tear.d[0], U = -0.35 * v.s; return { u, w, hw: u < U || u > tear.L ? 0 : tear.W * Math.sqrt(clamp((u - U) / (0.45 * v.s))) * Math.pow(1 - Math.max(0, u) / tear.L, 0.8) }; };
  const open = (X, Z) => tear && (() => { const r = rift(X, Z); return Math.abs(r.w) < r.hw; })();
  const parted = (X, Z) => { if (!tear) return [X, Z]; const r = rift(X, Z); if (r.hw <= 0) { return [X, Z]; } const k = 0.34 * r.hw * Math.exp(-Math.max(0, Math.abs(r.w) - r.hw) / 60) * Math.sign(r.w || 1); return [X - tear.d[1] * k, Z + tear.d[0] * k]; };
  const lightAt = (X, Z) => { const dx = X - wcX, dz = Z - wcZ, rho = Math.hypot(dx, dz), th = Math.atan2(dx, -dz), d = Math.abs(rho - v.s), on = lit ? 1 : clamp(0.5 + (fr - Math.abs(th) / Math.PI) / (2 * (d / v.s / Math.PI + 0.012))), hurt = tear ? clamp((Math.abs(th - tear.c) * v.s) / 90) : 1; const foot = d - v.hoop[rho > v.s ? 0 : 1]; return ((on * hurt) / (1 + (d / THROW) ** 2)) * (1 - 0.75 * Math.exp(-((Math.max(0, foot) / 16) ** 2))); };
  const lines = [[], []], WIRE = +(process.env.WIRE ?? 0.075) * (S.vn === 'hood' ? 0.75 : 1), swing = 25 * clamp(st.glat / 1.5, -1, 1), dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const LW = HW.LAMPS.map((l, li) => { const [az, el, hw, hh, r, g, b] = l.split(' ').map(Number), A = (az + swing) * HW.rad, E = el * HW.rad, c = [Math.sin(A) * Math.cos(E), Math.sin(E), Math.cos(A) * Math.cos(E)], u = [Math.cos(A), 0, -Math.sin(A)], w = [c[1] * u[2] - c[2] * u[1], c[2] * u[0] - c[0] * u[2], c[0] * u[1] - c[1] * u[0]]; return { c, u, w, hw: Math.sin(hw * HW.rad), hh: Math.sin(hh * HW.rad), a: [1, 0.3, 0.5, 0.5, 0.5][li] * hw * hh * HW.rad * HW.rad * (0.2126 * r + 0.7152 * g + 0.0722 * b) }; });
  const gleam = (T, P) => { if (!WIRE) return 0; const E = [-P[0], v.h - P[1], -P[2]], n = Math.hypot(...E), V = E.map((x) => x / n); let s = 0; for (const L of LW) { const d = dot(L.c, T) + dot(V, T), e2 = ((L.hw * dot(L.u, T)) ** 2 + (L.hh * dot(L.w, T)) ** 2) / 3 + 0.045 * 0.045; s += (L.a / Math.sqrt(e2)) * Math.exp((-d * d) / (2 * e2)); } return WIRE * s; };
  const run = (fam, sample, keep) => {
    let cur = null; const L = lines[fam], end = () => { if (cur && cur.p.length > 1) L.push(cur); cur = null; };
    for (const [X0, Z0] of sample) {
      if (Z0 < Znear * 0.98 || Z0 > Zfar || open(X0, Z0)) { end(); continue; }
      const [X, Z] = parted(X0, Z0), q = Pt(X, Z), e = edge(q[0], q[1]) ** 2.2; if (e <= 0.0004) { end(); continue; }
      const h = 2, fz = (HW.sheet(v, p, X, Z + h) - HW.sheet(v, p, X, Z - h)) / (2 * h), shade = clamp(1 + 5.5 * fz, 0.45, 2.2), rho = Math.hypot(X - wcX, Z - wcZ), r = Math.hypot(X - p.lx0, Z - p.lz0) / p.R, foot1 = 1 - 1 / Math.pow(1 + r * r, 1.5);
      const crowd = fam ? 1 : Math.min(1, (v.f * v.h * cell) / (Z * Z) / v.row), far = 0.4 + 0.6 * Math.exp(-Math.max(0, rho - v.s) / 520);
      const st1 = (HW.sheet(v, p, X + (fam ? 0 : h), Z + (fam ? h : 0)) - HW.sheet(v, p, X - (fam ? 0 : h), Z - (fam ? h : 0))) / (2 * h), tl = Math.hypot(1, st1), shine = Math.min(0.22, gleam(fam ? [0, st1 / tl, 1 / tl] : [1 / tl, st1 / tl, 0], [X, HW.sheet(v, p, X, Z), Z])) * keep;
      const g = ((WIRE ? 0.0070 : 0.0185) * shade * far + shine * (0.55 + 0.45 * far)) * beside(q) * foot1 * crowd * e; let l = keep * lightAt(X, Z) * foot1 * e * Math.sqrt(crowd);
      if (lit && rho < v.s) l = Math.max(l, keep * (0.18 + 0.5 * (rho / v.s) ** 2) * foot1 * e);
      const gi = Math.round(Math.sqrt(g) * 90), li = Math.round(Math.sqrt(l) * 26); if (!gi && !li) { end(); continue; }
      const key = gi * 100 + li; if (!cur || cur.key !== key) { const last = cur && cur.p[cur.p.length - 1]; end(); const a = (gi / 90) ** 2, bb = (li / 26) ** 2; cur = { key, c: hex(add([a * 0.93, a * 0.97, a * 1.02], mul(lit ? mix3(G0, WHITE, 0.45 * bb) : G0, 0.62 * bb))), p: last ? [last] : [], w: v.thread * (1 + 0.25 * Math.min(1, bb)) }; }
      cur.p.push(q);
    } end();
  };
  const ink = (c) => (opt.daylight ? thread(c) : `stroke="${c}"`);
  const halfX = (Z) => ((0.5 * ew + 30) * Z) / v.f;
  for (let k = Math.floor((Znear - S.phase[1]) / cell) - 1; k * cell + S.phase[1] < Zfar; k++) { const Z = k * cell + S.phase[1], h = halfX(Z), s = [], d = Math.max(4, (5 * Z) / v.f); for (let X = -h; X <= h; X += d) s.push([X, Z]); run(0, s, keepV); }
  const xo = (((st.side || 0) * cell) % cell + cell) % cell; for (let X = -Math.ceil(halfX(Zfar) / cell) * cell + xo; X <= halfX(Zfar); X += cell) { const s = []; for (let Z = Znear * 0.98; Z <= Zfar; Z += Math.max(3, Z / 330)) s.push([X, Z]); run(1, s, keepU); }
  push(`<g fill="none" stroke-linejoin="round" mask="url(#part)" style="isolation:isolate">` + lines[0].map((l) => `<polyline points="${pts(l.p)}" ${ink(l.c)} stroke-width="${l.w.toFixed(2)}"/>`).join('') + `<g style="mix-blend-mode:lighten">` + lines[1].map((l) => `<polyline points="${pts(l.p)}" ${ink(l.c)} stroke-width="${l.w.toFixed(2)}"/>`).join('') + `</g></g>`);

  // ---- light on the sheet when its threads run too fast to be seen one by one ----
  const mat = `matrix(${M.map((q) => q.toFixed(4)).join(' ')} ${cx.toFixed(2)} ${cy.toFixed(2)})`, at = (th, r = 0, up = 0) => HW.toScreen(v, HW.hoop(v, p, th, r, up)), cut = (th) => tear && Math.abs(th - tear.c) < tear.g;
  const arc = (a, b, r = 0, up = 0) => { const runs = []; let c = []; const n = Math.max(6, Math.ceil(Math.abs(b - a) * 60)); for (let i = 0; i <= n; i++) { const th = a + ((b - a) * i) / n; if (cut(th)) { if (c.length > 1) runs.push(c); c = []; } else c.push(at(th, r, up)); } if (c.length > 1) runs.push(c); return runs; };
  if (lit) {
    const B = BOWL[stage]; push(`<radialGradient id="bowl" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1">` + STOPS.map((o, i) => `<stop offset="${o}" stop-color="${glow}" stop-opacity="${(B[i] * (0.25 + 0.75 * gone)).toFixed(3)}"/>`).join('') + `</radialGradient><linearGradient id="wall" gradientUnits="userSpaceOnUse" x1="0" y1="-1" x2="0" y2="1"><stop offset="0" stop-color="#000" stop-opacity="0"/><stop offset="0.4" stop-color="#000" stop-opacity="0.10"/><stop offset="0.75" stop-color="#000" stop-opacity="0.44"/><stop offset="1" stop-color="#000" stop-opacity="0.62"/></linearGradient>`);
    push(`<g mask="url(#part)"><circle r="1" fill="url(#bowl)" transform="${mat}" style="mix-blend-mode:screen"/><circle r="1" fill="url(#wall)" transform="${mat}"/></g>`);
  }
  const end = lit ? Math.PI : Math.max(0.02, fr) * Math.PI, pool = (lit ? 0.52 : 0.18 + 0.20 * gather) * (0.3 + 0.7 * gone);
  push(`<g fill="none" stroke="${glow}" mask="url(#part)" style="mix-blend-mode:screen"><g filter="url(#g16)">` + arc(-end, end).map((a) => `<polyline points="${pts(a)}" stroke-width="42" stroke-opacity="${pool.toFixed(3)}" stroke-linejoin="round"/>`).join('') + `</g></g>`);

  // ---- the hardware, traced ----
  let hw = null; if (raw) { const d = HW.develop(raw, { fill: opt.fill || null, fillBy: +(process.env.FILL || 0.2), glow: lit ? 1 : 1.26, exposure: +(process.env.EXPO || 0.48), top: lit ? 0 : stage === 'build' ? 0.5 + 0.35 * S.bq : 0.5 }); S.unlit = d.unlit; hw = HW.png(d); }
  // the lamp's bloom in the eye
  add2.push(`<g fill="none" stroke="${glow}"><g filter="url(#g6)">` + arc(-end, end, 0, v.tube).map((a) => `<polyline points="${pts(a)}" stroke-width="${lit ? 15 : 8 + 4 * gather}" stroke-opacity="${lit ? 0.62 : (0.20 + 0.30 * gather).toFixed(3)}" stroke-linejoin="round"/>`).join('') + `</g></g>`);

  // ---- the tear: the sheet's own threads end at the rift, frayed and hot ----
  if (tear) {
    const o = [wcX + tear.d[0] * v.s, wcZ + tear.d[1] * v.s], c = 40, soft = [], fib = []; let n = 0;
    for (const fam of [0, 1]) for (let k = -12; k <= 12; k++) for (const dir of [1, -1]) {
      // walk along the thread and find where it leaves the rift on this side
      const q = (t) => fam ? [o[0] + (k + 0.5) * c, o[1] + t] : [o[0] + t, o[1] + (k + 0.5) * c]; let hit = null;
      for (let t = dir * 520; dir * t > -520; t -= dir * 3) if (open(...q(t))) { hit = t + dir * 3; break; } if (hit === null) continue;
      const len = 96, a = []; for (let i = 0; i <= 10; i++) { const [X, Z] = parted(...q(hit + dir * (len * i) / 10)); a.push(Pt(X, Z)); }
      if (edge(...a[0]) < 0.3) continue; n++;
      for (let i = 0; i < 10; i++) soft.push([a[i], a[i + 1], Math.pow(1 - i / 10, 2.1)]);
      const [X, Z] = parted(...q(hit)), h0 = HW.sheet(v, p, X, Z), hh = (x) => { const y = Math.sin(x * 127.1 + st.rpm) * 43758.5453; return y - Math.floor(y); };   // its fibres hang on into the hole, each its own way
      for (let j = 0; j < 3; j++) { const l = 9 + 24 * hh(n * 3.7 + j), side = (hh(n * 1.3 + j * 5.1) - 0.5) * 26, sag = 4 + 15 * hh(n * 7.9 + j * 2.3), f = []; for (let i = 0; i <= 7; i++) { const t = i / 7, u = -dir * l * t, w = side * t * t; f.push(HW.toScreen(v, [X + (fam ? w : u), h0 - sag * t * t, Z + (fam ? u : w)])); } fib.push(f); }
    }
    const hot = hex(mix3(A0, WHITE, 0.45)), ln = (a, b, w, c, o) => `<line x1="${f1(a[0])}" y1="${f1(a[1])}" x2="${f1(b[0])}" y2="${f1(b[1])}" stroke="${c}" stroke-width="${w}" stroke-opacity="${o.toFixed(3)}"/>`;
    add2.push(`<g fill="none" stroke-linecap="round"><g filter="url(#g6)">` + soft.map(([a, b, e]) => ln(a, b, 9, CAUTION, 0.42 * e)).join('') + `</g>` + soft.map(([a, b, e]) => ln(a, b, (v.thread * (0.9 + 0.5 * e)).toFixed(2), e > 0.8 ? hot : CAUTION, 0.95 * e)).join('') + fib.map((f) => f.slice(1).map((b, i) => ln(f[i], b, (1.7 - 0.13 * i).toFixed(2), i < 2 ? hot : CAUTION, 0.92 - 0.11 * i)).join('')).join('') + `</g>`);
  }

  // ---- where the car really goes, while it slides ----
  const sl = ss(4, 8, Math.abs(st.beta || 0));
  if (st.mph > 11 && sl > 0) { const b = S.b, dir = [Math.sin(b), Math.cos(b)], dx = p.lx0 - wcX, dz = p.lz0 - wcZ, m = dx * dir[0] + dz * dir[1], room = -m + Math.sqrt(m * m + v.s * v.s - dx * dx - dz * dz) - 34, L = Math.min(230, room), L0 = Math.min(100, L * 0.45), P = (l, w) => Pt(p.lx0 + dir[0] * l + dir[1] * w, p.lz0 + dir[1] * l - dir[0] * w), wd = S.vn === 'hood' ? 34 : 26, bk = S.vn === 'hood' ? 60 : 42, col = Math.abs(st.beta) > 6 ? CAUTION : INK; push(`<g fill="none" stroke="${col}" stroke-opacity="${(0.9 * sl).toFixed(3)}" stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round"><polyline points="${pts([P(L0, 0), P(L, 0)])}"/><polyline points="${pts([P(L - bk, wd), P(L, 0), P(L - bk, -wd)])}"/></g>`); }
  push(`</g>`);

  // ---- gear, speed and figures stand still in front ----
  const gs = v.gearCap / 0.7, key = () => '', LAB = S.vn === 'hood' ? GREY_H : GREY, said = [], T = (x, y, a, f, w, s, c, t, e = '') => { said.push(`<text x="${f1(x)}" y="${f1(y)}" text-anchor="${a}" font-family="${f}" font-weight="${w}" font-size="${f1(s)}" stroke-width="${2 * (c === LAB ? GROW_L : GROW)}"${e}>${t}</text>`); push(`<text x="${f1(x)}" y="${f1(y)}" text-anchor="${a}" font-family="${f}" font-weight="${w}" font-size="${f1(s)}" fill="${c}"${e}>${t}</text>`); };
  if (lit) push(`<g mask="url(#underTop)">` + [['g40', 0.55, 26], ['g16', 0.85, 10]].map(([f, o, w]) => `<text x="1920" y="${v.gearY}" text-anchor="middle" font-family="Saira Condensed" font-weight="800" font-size="${f1(gs)}" fill="${glow}" stroke="${glow}" stroke-width="${w}" stroke-linejoin="round" opacity="${o}" filter="url(#${f})">${st.gear}</text>`).join('') + `</g>`);
  T(1920, v.gearY, 'middle', 'Saira Condensed', 800, gs, lit ? '#FFFFFF' : INK, st.gear, key(6));
  const sp = v.speedCap / 0.7, adv = sp * 0.6, dg = String(st.mph), x0 = 1920 - (dg.length * adv) / 2; [...dg].forEach((d, i) => T(x0 + adv * (i + 0.5) + (i === 0 && dg.length === 3 && d === '1' ? sp * 0.11 : 0), v.speedY, 'middle', 'Saira', v.compact ? 500 : 300, sp, INK, d, key(5)));
  T(x0 + dg.length * adv + 14, v.speedY, 'start', 'Saira Condensed', 700, (v.compact ? 50 : 36) / 0.7, LAB, 'MPH', ` letter-spacing="3"` + key(4));
  const metric = (x, a, l, t) => { T(x, ySide, a, 'Saira Condensed', 600, 44 / 0.7, INK, t, key(4)); T(x, ySide + 43, a, 'Saira Condensed', 700, 27 / 0.7, LAB, l, ` letter-spacing="1.6"` + key(4)); };
  if (!v.compact) { if (st.boost > 0.5) metric(1920 - v.metricDx, 'end', 'BOOST PSI', st.boost.toFixed(1)); if (!st.free) metric(1920 + v.metricDx, 'start', `LAP ${st.lapNo || 3}`, st.lap); }
  // TJX's pearl logo at the size of a car's logo: comp.py lays the picture in, because the SVG tool draws none
  const lh = v.compact ? 62 : S.vn === 'hood' ? 42 : 46, lw = Math.round(lh * 2.4237), logo = [EX + ew - lw - (v.compact ? 60 : 40), EY + (v.compact ? 32 : S.vn === 'hood' ? 24 : 28), lw, lh, opt.daylight ? 1 : 0];
  if (opt.daylight) { const i = out.findIndex((s) => s.includes('<!--SHADE-->')), [lx, ly, bw, bh] = logo; out[i] = out[i].replace('<!--SHADE-->', `<g filter="url(#shade)" opacity="${SHADE}" fill="#000" stroke="#000" stroke-width="${2 * GROW}" stroke-linejoin="round">` + said.join('') + `<rect x="${lx}" y="${ly}" width="${bw}" height="${bh}"/></g>`); }
  push(`</svg>`); const head = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><defs>` + [['g3', 2.5], ['g6', 6], ['g16', 16]].map(([n, s]) => `<filter id="${n}" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="${s}"/></filter>`).join('') + `<clipPath id="env"><rect x="${EX}" y="${EY}" width="${ew}" height="${eh}"/></clipPath></defs><rect width="3840" height="2160" fill="#000"/><g clip-path="url(#env)">`; return { svg: out.join('\n'), add: head + add2.join('\n') + '</g></svg>', hw, logo };
}
// a wire over a light bonnet: the same light as over black, carried by a light grey thread of low opacity, so it shows in the dark pool and nowhere as a dark net
const BONNET = 0.74;
function thread(c) { const q = [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16) / 255), m = Math.max(...q), a = Math.min(1, Math.max(0.004, m / BONNET)); return `stroke="#${q.map((x) => Math.round(255 * Math.min(1, x / a)).toString(16).padStart(2, '0')).join('')}" stroke-opacity="${a.toFixed(3)}"`; }
const POOL = +(process.env.POOL || 0.93), SHADE = +(process.env.SHADE || 0.97), GROW = +(process.env.GROW || 16), SOFT = +(process.env.SOFT || 14), REACH = +(process.env.REACH || 1.2), GROW_L = +(process.env.GROW_L || 28);
function ground(v, p, st) {
  const pts = Array.from({ length: 180 }, (_, i) => HW.toScreen(v, HW.hoop(v, p, (i * Math.PI) / 90))), X = pts.map((q) => q[0]), Y = pts.map((q) => q[1]), x0 = Math.min(...X), x1 = Math.max(...X), y0 = Math.min(...Y), y1 = Math.max(...Y), k = 2.3;
  const stops = Array.from({ length: 21 }, (_, i) => { const r = (i / 20) * k, u = Math.min(1, Math.max(0, (r - REACH) / (k - REACH))); return `<stop offset="${(i / 20).toFixed(3)}" stop-color="#000" stop-opacity="${(POOL * (1 - u * u * (3 - 2 * u))).toFixed(4)}"/>`; }).join('');
  return `<radialGradient id="under" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1">${stops}</radialGradient><circle r="1" fill="url(#under)" transform="translate(${((x0 + x1) / 2).toFixed(1)} ${((y0 + y1) / 2).toFixed(1)}) scale(${(((x1 - x0) / 2) * k).toFixed(1)} ${(((y1 - y0) / 2) * k).toFixed(1)})"/><filter id="shade" filterUnits="userSpaceOnUse" x="1000" y="1480" width="1840" height="520"><feGaussianBlur stdDeviation="${SOFT}"/></filter>` + '<!--SHADE-->';
}
module.exports = { setup, frame, STATES, VIEWS };
if (require.main === module) {
  const L = { cockpit: 'C', hood: 'H', compact: 'K' }, jobs = [];
  for (const vn of Object.keys(VIEWS)) for (const st of STATES) { const n = `R26_${L[vn]}_${st.id}`; if (ONLY.test(n)) jobs.push({ n, S: setup(vn, st) }); if (vn === 'hood' && ['A_rest_cruise', 'C_shift_steady'].includes(st.id) && ONLY.test(n + '_daylight')) jobs.push({ n: n + '_daylight', S: setup(vn, st), opt: { daylight: true } }); }
  const raws = HW.trace(jobs.map((j) => j.S.job())), fills = HW.fill(jobs.map((j) => j.S.job())); const rep = [];
  jobs.forEach((j, i) => { const F = frame(j.S, raws[i], { ...j.opt, fill: fills[i] }); fs.writeFileSync(path.join(OUT, j.n + '.svg'), F.svg); fs.writeFileSync(path.join(OUT, j.n + '.add.svg'), F.add); fs.writeFileSync(path.join(OUT, j.n + '.hw.png'), F.hw); fs.writeFileSync(path.join(OUT, j.n + '.win'), j.S.win.join(' ') + '\n\n' + F.logo.join(' ')); rep.push(`${j.n}: unlit metal p95 ${j.S.unlit.p95.toFixed(3)} max ${j.S.unlit.max.toFixed(3)}, gone ${j.S.gone.toFixed(2)}`); });
  console.log(rep.join('\n'));
}
