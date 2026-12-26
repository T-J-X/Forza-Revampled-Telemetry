// GeodesicWell board R2 generator: full 3840x2160 SVG frames, cockpit and hood.
// Scratch tool (not in the repo). Usage: node gen.js OUTDIR
const fs = require('fs');
const path = require('path');
const OUT = process.argv[2] || 'out';
fs.mkdirSync(OUT, { recursive: true });

const LOGO = fs.readFileSync(process.argv[3] || 'porsche.svg').toString('base64');

// ---------- palette (tokens) ----------
const INK = '#F4F7FB';
const PRIMARY = '#539BFF';                                              // adasHud primary #3B82F6, primary_text
const ACCENT = '#38BDF8';                                               // adasHud accent
const SHIFT = '#FFFFFF';                                                // adasHud with_distinct_shift: white
const CAUTION = '#FFB020';
const WARN = '#FF2D3A';

// ---------- views ----------
// Level-horizon pinhole over the floor (floor units u). y = H + f*(h - height)/Z, x = 1920 + f*X/Z.
const CELLS = (process.env.CELLS || '44,54').split(',').map(Number);
const VIEWS = {
  cockpit: {
    anchor: [1920, 1835], env: [-720, -320, 1440, 560],
    H: 1470, f: 835, h: 500, Zc: 1420, s: 330,
    gearCap: 176, gearY: 1710, speedCap: 84, speedY: 2056, ball: 26, jewel: [32, 20], slide: [445, 174, 85],
    reach: 1500, dissolve: 110, cell: CELLS[0], metricDx: 430, rift: -0.82, thread: 2, rimW: [15, 7.5], row: 7.5,
  },
  hood: {
    anchor: [1920, 1760], env: [-880, -220, 1760, 400],
    H: 1556, f: 980, h: 240, Zc: 1560, s: 360,
    gearCap: 150, gearY: 1702, speedCap: 78, speedY: 1930, ball: 20, jewel: [30, 16], slide: [486, 48, 48],
    reach: 1500, dissolve: 90, cell: CELLS[1], metricDx: 480, rift: -1.12, thread: 2, rimW: [15, 7.5], row: 5,
  },
  compact: {
    anchor: [1920, 1835], env: [-600, -270, 1200, 540], compact: true,
    H: 1512, f: 835, h: 500, Zc: 1420, s: 330,
    gearCap: 168, gearY: 1752, speedCap: 84, speedY: 2088, ball: 28, jewel: [34, 22], slide: [445, 174, 61],
    reach: 1300, dissolve: 80, cell: 54, metricDx: 330, rift: -0.82, thread: 3, rimW: [18, 9], row: 9,
  },
};

// Printed text: INK at 0.49 over black as one solid grey (luminance 0.19, under the 0.20 cap), so no thread shows through it.
const GREY = "#78797B";
// Light stays on a thread up to 1.5 lines a second and has spread over the sheet at 2.5 (nothing lit may flash past 3).
const MOVING = [1.5, 2.5];
// The lit cup's glow by radius (0 the bottom, 1 the rim), the pool either side of the lit arc (rest, lit) and its width.
const GLOW = { shift: [[0, 0.20], [0.45, 0.34], [0.8, 0.58], [1, 0.78]], limiter: [[0, 0.16], [0.45, 0.30], [0.8, 0.52], [1, 0.72]], pool: [0.34, 0.50], width: 44 };

function cam(v) {
  return (X, Y, Z) => [1920 + (v.f * X) / Z, v.H + (v.f * (v.h - Y)) / Z];
}

// Surface: z = -D exp(-rho^2 / (2 s^2)), centre (wx, wz) relative to the puck plan point (0, Zc).
function height(st, v, X, Z) {
  const dx = X - st.wx, dz = Z - (v.Zc + st.wz);
  return -st.D * Math.exp(-(dx * dx + dz * dz) / (2 * v.s * v.s));
}

const f2 = (n) => (Math.round(n * 10) / 10).toString();

function pts(arr) {
  return arr.map((p) => f2(p[0]) + ',' + f2(p[1])).join(' ');
}

// ---------- states ----------
// rpm on the review car: idle 900, limiter 9000 (EngineMaxRpm), shift 97% = 8730, on_limiter in at 0.985 x 9000 = 8865.
const IDLE = 900, LIM = 9000, SHIFT_RPM = 8730, ONLIM = 8865, STAGE1 = 0.85 * SHIFT_RPM;
function revFrac(rpm) { return Math.max(0, Math.min(1, (rpm - IDLE) / (LIM - IDLE))); }

// D: resting dent from the ball's weight (1 g vertical) plus |G| horizontal, capped.
function well(v, glat, glong) {
  const k = v.s / 150; // the research's well scaled to s
  const mag = Math.hypot(glat, glong);
  const D = Math.min(64 * k, 48 * k + 16 * k * mag);
  // felt force = -a: braking (glong<0) slides the well ahead (+Z); right turn felt left (glat>0 -> well to -X).
  const ease = (g, lim) => lim * (1 - Math.exp((-0.5 * v.s * Math.abs(g)) / lim));
  return { D, wx: -Math.sign(glat) * ease(glat, v.slide[0]), wz: glong < 0 ? ease(glong, v.slide[1]) : -ease(glong, v.slide[2]) };
}

const STATES = [
  { id: 'A_rest_cruise', label: 'A · cruise (rest stage)', rpm: 5200, gear: '4', mph: 118, glat: 0.18, glong: 0.08, boost: 8.4, lap: '1:42.6', flow: 0.0, beta: 1 },
  { id: 'B_buildup', label: 'B · build-up (from 0.85 x shift_rpm)', rpm: 8150, gear: '4', mph: 131, glat: 0.05, glong: 0.42, boost: 21.7, lap: '1:42.9', flow: 0.3, beta: 0 },
  { id: 'C_shift_steady', label: 'C · shift (steady, at shift_rpm)', rpm: 8760, gear: '4', mph: 136, glat: 0.05, glong: 0.40, boost: 22.0, lap: '1:42.9', flow: 0.45, beta: 0 },
  { id: 'D1_limiter_on', label: 'D1 · limiter: rim white-hot steady, jewel on-frame (10 Hz)', rpm: 8900, gear: '4', mph: 138, glat: 0.04, glong: 0.38, boost: 22.1, lap: '1:43.0', flow: 0.5, beta: 0, strobe: true },
  { id: 'D2_limiter_off', label: 'D2 · limiter: jewel off-frame', rpm: 8900, gear: '4', mph: 138, glat: 0.04, glong: 0.38, boost: 22.1, lap: '1:43.0', flow: 0.5, beta: 0, strobe: false },
  { id: 'E_braking', label: 'E · braking 1.2 g (well slides ahead)', rpm: 4300, gear: '3', mph: 74, glat: 0.0, glong: -1.2, boost: 0.0, lap: '1:43.1', flow: 0.7, beta: 0 },
  { id: 'F_grip_tear', label: 'F · grip loss: the rim tears (signature)', rpm: 7100, gear: '3', mph: 82, glat: -0.96, glong: -0.3, boost: 14.2, lap: '1:43.4', flow: 0.2, beta: 27, tear: { side: 1, len: 0.85 } },
  { id: 'H_hairpin', label: 'H · hairpin, 1.1 g right at 35 mph: the path bends round', rpm: 6200, gear: '2', mph: 35, glat: 1.1, glong: 0.1, boost: 9.6, lap: '1:44.0', flow: 0.3, beta: 3 },
  { id: 'I_corner_100', label: 'I · fast bend, 1.2 g left at 100 mph', rpm: 7000, gear: '4', mph: 100, glat: -1.2, glong: 0.05, boost: 15.3, lap: '1:44.4', flow: 0.6, beta: -2 },
  { id: 'J_launch', label: 'J · full throttle in 2nd, 1.1 g', rpm: 7000, gear: '2', mph: 41, glat: 0.05, glong: 1.1, boost: 23.4, lap: '0:03.2', lapNo: 1, flow: 0.4, beta: 0 },
  { id: 'G1_parallax_rest', label: 'G1 · parallax proof, t = 0 (0 g)', rpm: 6000, gear: '5', mph: 67, glat: 0, glong: 0, boost: 12.0, lap: '1:42.6', flow: 0.0, beta: 0, proof: 0 },
  { id: 'G2_parallax_1g', label: 'G2 · parallax proof, t = +1/6 s (1 g right turn)', rpm: 6000, gear: '5', mph: 67, glat: 1.0, glong: 0, boost: 12.0, lap: '1:42.6', flow: 0.0 + (30 * (1 / 6)) / 4, beta: 0, proof: 1 },
];

function stageOf(st) {
  if (st.rpm >= ONLIM) return 'limiter';
  if (st.rpm >= SHIFT_RPM) return 'shift';
  if (st.rpm >= STAGE1) return 'build';
  return 'rest';
}

// ---------- frame ----------
function frame(vname, st, opt = {}) {
  const v = VIEWS[vname];
  const P = cam(v);
  const w = well(v, st.glat, st.glong);
  const S = { ...w };
  const stage = stageOf(st);
  const [ax, ay] = v.anchor;
  const [ex, ey, ew, eh] = v.env;
  const EX = ax + ex, EY = ay + ey;
  const out = [];
  const push = (s) => out.push(s);
  const bg = opt.daylight ? '#B9BEC4' : '#000000';
  push(`<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="3840" height="2160" viewBox="0 0 3840 2160">`);
  push(`<defs>
<filter id="g6" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="6"/></filter>
<filter id="g16" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="16"/></filter>
<filter id="g40" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="30"/></filter>
<filter id="g3" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="2.5"/></filter>
<filter id="g30" x="-80%" y="-80%" width="260%" height="260%"><feGaussianBlur stdDeviation="30"/></filter>
<radialGradient id="pool"><stop offset="0" stop-color="#000" stop-opacity="0.86"/><stop offset="0.5" stop-color="#000" stop-opacity="0.72"/><stop offset="1" stop-color="#000" stop-opacity="0"/></radialGradient>
<radialGradient id="ballBody" cx="0.5" cy="0.5" r="0.5">
 <stop offset="0" stop-color="#2A2F36"/><stop offset="0.62" stop-color="#14171B"/><stop offset="0.9" stop-color="#3A414A"/><stop offset="1" stop-color="#7A848F"/></radialGradient>
<linearGradient id="ballSky" x1="0" y1="0" x2="0" y2="1">
 <stop offset="0" stop-color="#DDE6F0" stop-opacity="0.85"/><stop offset="0.38" stop-color="#9AA6B3" stop-opacity="0.55"/><stop offset="0.5" stop-color="#000" stop-opacity="0"/></linearGradient>

<radialGradient id="ballShadow"><stop offset="0" stop-color="#000" stop-opacity="0.95"/><stop offset="1" stop-color="#000" stop-opacity="0"/></radialGradient>
<clipPath id="env"><rect x="${EX}" y="${EY}" width="${ew}" height="${eh}"/></clipPath>
<linearGradient id="topFade" gradientUnits="userSpaceOnUse" x1="0" y1="${EY}" x2="0" y2="${EY + 44}"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset="0.4" stop-color="#fff" stop-opacity="0.35"/><stop offset="1" stop-color="#fff" stop-opacity="1"/></linearGradient>
<mask id="underTop" maskUnits="userSpaceOnUse" x="${EX}" y="${EY}" width="${ew}" height="${eh}"><rect x="${EX}" y="${EY}" width="${ew}" height="${eh}" fill="url(#topFade)"/></mask>
<linearGradient id="farFade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#fff" stop-opacity="1"/></linearGradient>
<linearGradient id="sideFade" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset="0.1" stop-color="#fff" stop-opacity="1"/><stop offset="0.9" stop-color="#fff" stop-opacity="1"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
</defs>`);
  push(`<rect width="3840" height="2160" fill="${bg}"/>`);

  // ----- lattice -----
  const Zpuck = v.Zc;
  const Znear = (v.f * v.h) / (EY + eh - v.H); // near edge of the envelope
  const Zfar = Zpuck + v.reach;
  const yFar = v.H + (v.f * v.h) / Zfar;
  const cell = v.cell;
  const phase = (st.flow * cell) % cell; // world flow along +Z toward the driver
  // Lines a second that pass a fixed point: cross threads by the forward speed, rails by the sideways speed.
  const ms = st.mph * 0.44704, rate = (10 * ms) / (ms + 8), bRad = ((st.beta || 0) * Math.PI) / 180;
  const keepOf = (hz) => { const t = Math.max(0, Math.min(1, (hz - MOVING[0]) / (MOVING[1] - MOVING[0]))); return 1 - t * t * (3 - 2 * t); };
  const keepV = keepOf(rate * Math.abs(Math.cos(bRad))), keepU = keepOf(rate * Math.abs(Math.sin(bRad)));
  const gone = 0.55 * (1 - keepV) + 0.45 * (1 - keepU);
  const lat = [];
  const cup = [];
  const tear = st.tear;
  const wcX = S.wx, wcZ = v.Zc + S.wz;
  // Tear: a rift in the floor cloth, from the ring's side point on the sliding side outward.
  // Rift frame: u along the rift (0 at the ring), w across it. Half-width hw(u) tapers to 0 at Lr.
  const TW0 = tear ? 130 * tear.len : 0;
  const TLr = tear ? 1.35 * v.s * tear.len : 0;
  const tdir = tear ? [tear.side * Math.cos(v.rift), Math.sin(v.rift)] : [1, 0]; // opens toward the driver's side of the floor
  const riftFrame = (X, Z) => {
    const ox = wcX + tdir[0] * v.s, oz = wcZ + tdir[1] * v.s;
    const dx = X - ox, dz = Z - oz;
    const u = dx * tdir[0] + dz * tdir[1];
    const w = -dx * tdir[1] + dz * tdir[0];
    const hw = u < -0.35 * v.s || u > TLr ? 0 : TW0 * Math.max(0, Math.min(1, (u + 0.35 * v.s) / (0.35 * v.s))) * (1 - Math.max(0, u) / TLr);
    return { u, w, hw, ox, oz };
  };
  const inTear = (X, Z) => {
    if (!tear) return 0;
    const r = riftFrame(X, Z);
    return Math.abs(r.w) < r.hw ? 1 : 0;
  };
  // cloth retracts from the cut: points beside the rift are pushed away from it
  const retract = (X, Z) => {
    if (!tear) return [X, Z];
    const r = riftFrame(X, Z);
    if (r.hw <= 0) return [X, Z];
    const d = Math.abs(r.w) - r.hw;
    if (d < 0) return [X, Z];
    const push = 0.45 * r.hw * Math.exp(-d / 45) * Math.sign(r.w || 1);
    return [X - tdir[1] * push, Z + tdir[0] * push];
  };
  const cutEnds = [];
  // the sheet ends softly at the envelope's sides too (10% each side)
  const sideAt0 = (x) => { const t = Math.max(0, Math.min(1, Math.min(x - EX, EX + ew - x) / (0.1 * ew))); return t * t * (3 - 2 * t); };
  const sideAt = (x, y = 0) => {
    if (!v.compact) return sideAt0(x);
    const qx = Math.max(0, Math.abs(x - (EX + ew / 2)) - (ew / 2 - 150)), qy = Math.max(0, y - (EY + eh - 90));
    const t = Math.max(0, Math.min(1, 1 - Math.hypot(qx / 150, qy / 90)));
    return t * t * (3 - 2 * t);
  };
  const yMid = v.H + (v.f * v.h) / v.Zc;
  const alphaAt = (Z, y, x = 1920) => {
    const u = Math.min(1, Math.abs(x - 1920) / (0.5 * ew)), top = yFar + (yMid - yFar) * (1 - Math.sqrt(1 - u * u));
    const t = Math.max(0, Math.min(1, (y - top) / v.dissolve));
    return t * t * (3 - 2 * t);
  };
  const crowd = (Z) => Math.min(1, (v.f * v.h * cell) / (Z * Z) / v.row);
  const shade = (X, Z) => {
    // far wall faces the eye: brighter; near wall faces away: dimmer (B4 crowding sells depth)
    const e = 2;
    const fz = (height(S, v, X, Z + e) - height(S, v, X, Z - e)) / (2 * e);
    return Math.max(0.45, Math.min(2.4, 1 + 5.5 * fz));
  };
  const lit = stage === 'shift' || stage === 'limiter';
  const frNow = revFrac(st.rpm);
  // light from the lit arc that reaches a thread at plan distance d from it (a line light, softened)
  const rimLight = (X, Z) => {
    const dx = X - wcX, dz = Z - wcZ, rho = Math.hypot(dx, dz), th = Math.abs(Math.atan2(dx, -dz)) / Math.PI;
    const d = Math.abs(rho - v.s), reach = d / v.s / Math.PI + 0.012;
    const on = lit ? 1 : Math.max(0, Math.min(1, 0.5 + (frNow - th) / (2 * reach)));
    return on / (1 + (d / 34) ** 2);
  };
  const ell = (() => {
    // the rim's ellipse from its own outline: centre and half axes
    const ring = []; for (let i = 0; i < 360; i++) { const th = (i * Math.PI) / 180, X = wcX + v.s * Math.sin(th), Z = wcZ - v.s * Math.cos(th); ring.push(P(X, height(S, v, X, Z), Z)); }
    let A = 0, cx = 0, cy = 0, xx = 0, yy = 0, xy = 0;
    for (let i = 0; i < 360; i++) { const a = ring[i], b = ring[(i + 1) % 360], x0 = a[0] - 1920, y0 = a[1] - v.H, x1 = b[0] - 1920, y1 = b[1] - v.H, q = x0 * y1 - x1 * y0; A += q / 2; cx += (x0 + x1) * q / 6; cy += (y0 + y1) * q / 6; xx += (x0 * x0 + x0 * x1 + x1 * x1) * q / 12; yy += (y0 * y0 + y0 * y1 + y1 * y1) * q / 12; xy += (x0 * y1 + 2 * x0 * y0 + 2 * x1 * y1 + x1 * y0) * q / 24; }
    cx /= A; cy /= A; const mxx = xx / A - cx * cx, myy = yy / A - cy * cy, mxy = xy / A - cx * cy;
    // symmetric square root of 4M maps the unit disc onto the ellipse
    const a4 = 4 * mxx, b4 = 4 * mxy, d4 = 4 * myy, det = Math.sqrt(a4 * d4 - b4 * b4), tr = Math.sqrt(a4 + d4 + 2 * det);
    const m = [(a4 + det) / tr, b4 / tr, b4 / tr, (d4 + det) / tr];
    return { cx, cy, m, k: m[0] * m[3] - m[1] * m[2] };
  })();
  // how much of the grey sheet is left at a screen point: none in a lit bowl, all of it 56 px outside the rim
  const sheetAt = (p) => {
    if (!lit) return 1;
    const x = p[0] - 1920 - ell.cx, y = p[1] - v.H - ell.cy, q = Math.hypot((ell.m[3] * x - ell.m[2] * y) / ell.k, (ell.m[0] * y - ell.m[1] * x) / ell.k);
    if (q <= 1) return 0;
    const t = Math.min(1, (Math.hypot(x, y) * (1 - 1 / q)) / 56);
    return t * t * (3 - 2 * t);
  };
  const threads = [], embers = [];
  const riftDist = (X, Z) => {
    const r = riftFrame(X, Z), U = [-0.35 * v.s, TLr];
    const uc = Math.max(U[0], Math.min(U[1], r.u));
    const hw = TW0 * Math.max(0, Math.min(1, (uc + 0.35 * v.s) / (0.35 * v.s))) * (1 - Math.max(0, uc) / TLr) * 1.40;
    return Math.hypot(r.u - uc, Math.max(0, Math.abs(r.w) - hw));
  };
  const strand = (list, prev, p, a) => { const q = Math.round(a * 24) / 24, L = list[list.length - 1]; if (L && L.open && L.a === q) L.p.push(p); else list.push({ a: q, p: [prev, p], open: true }); };
  const close = (list) => { if (list.length) list[list.length - 1].open = false; };
  function emitLine(sample, keep, torn4 = false, cross = false) {
    // sample: array of [X,Z]; emit segments with alpha buckets
    let cur = null;
    let curCup = null;
    const flush = () => { if (cur && cur.p.length > 1) lat.push(cur); cur = null; };
    const flushCup = () => { if (curCup && curCup.p.length > 1) cup.push(curCup); curCup = null; };
    let prevP = null, prevTorn = false, prevT = null, prevXZ = null, prevR = null, prevE = null;
    close(embers);
    if (threads.length) threads[threads.length - 1].open = false;
    for (const [X0, Z0] of sample) {
      if (Z0 < Znear * 0.98 || Z0 > Zfar + 1) { flush(); flushCup(); prevP = null; prevT = null; continue; }
      const torn = inTear(X0, Z0);
      const [X, Z] = retract(X0, Z0);
      const Y = height(S, v, X, Z);
      const p = P(X, Y, Z);
      const near = tear ? 1 / (1 + (riftDist(X, Z) / 20) ** 2) : 0;
      const a = alphaAt(Z, p[1], p[0]) * (cross ? crowd(Z) : 1) * shade(X, Z) * sideAt(p[0], p[1]) * (1 - 0.9 * near) * sheetAt(p);
      if (tear && torn4) {
        const d = prevXZ ? [X0 - prevXZ[0], Z0 - prevXZ[1]] : [0, 0], l = Math.hypot(d[0], d[1]) || 1;
        if (torn && !prevTorn && prevP) cutEnds.push({ X: prevR[0], Z: prevR[1], dx: d[0] / l, dz: d[1] / l, a: 1 });
        if (!torn && prevTorn) cutEnds.push({ X, Z, dx: -d[0] / l, dz: -d[1] / l, a: 1 });
        prevXZ = [X0, Z0]; prevR = [X, Z];
        const g = torn ? 0 : alphaAt(Z, p[1], p[0]) * sideAt(p[0], p[1]) * near;
        if (prevE && g > 0.02) strand(embers, prevE, p, g); else close(embers);
        prevE = torn ? null : p;
      }
      prevTorn = torn; prevP = torn ? null : p;
      if (torn4) continue;
      if (torn || alphaAt(Z, p[1], p[0]) * sideAt(p[0], p[1]) <= 0.02) { flush(); flushCup(); prevT = null; if (threads.length) threads[threads.length - 1].open = false; continue; }
      const bucket = Math.round(a * 8) / 8;
      if (bucket <= 0) flush(); else {
        if (!cur || cur.a !== bucket) { const last = cur && cur.p[cur.p.length - 1]; flush(); cur = { a: bucket, p: last ? [last] : [] }; }
        cur.p.push(p);
      }
      const e = keep * rimLight(X, Z) * alphaAt(Z, p[1], p[0]) * sideAt(p[0], p[1]);
      if (prevT && e > 0.012) { const q = Math.round(e * 24) / 24; const L = threads[threads.length - 1]; if (L && L.open && L.a === q) L.p.push(p); else threads.push({ a: q, p: [prevT, p], open: true }); } else if (threads.length) threads[threads.length - 1].open = false;
      prevT = p;
      const rho = Math.hypot(X - wcX, Z - wcZ);
      if (lit && rho < v.s && keep > 0.02) { if (!curCup) curCup = { p: [], a: keep }; curCup.p.push(p); } else flushCup();
    }
    flush(); flushCup();
  }
  const Xspan = 1100 * (Zfar / Znear);
  // lines of constant Z (cross lines), flowing toward the driver
  for (let k = -2; Znear + k * cell < Zfar + cell; k++) {
    const Z = Znear + k * cell + phase;
    const s = [];
    for (let X = -Xspan; X <= Xspan; X += 8) s.push([X, Z]);
    emitLine(s, keepV, false, true);
  }
  // lines of constant X (rails), rotated? keep axis-aligned to velocity (no rotation on the board)
  const xoff = st.proof ? 0 : 0;
  for (let X = -Math.ceil(Xspan / cell) * cell + xoff; X <= Xspan; X += cell) {
    const s = [];
    for (let Z = Znear * 0.98; Z <= Zfar; Z += 6) s.push([X, Z]);
    emitLine(s, keepU);
  }
  if (tear) {
    // the weave at the tear, hung from the rift itself
    const o = [wcX + tdir[0] * v.s, wcZ + tdir[1] * v.s], R = TLr + 0.5 * v.s, cell = 36;
    for (let k = -Math.ceil(R / cell); k <= Math.ceil(R / cell); k++) {
      const a = [], b = [];
      for (let q = -R; q <= R; q += 4) { a.push([o[0] + q, o[1] + k * cell]); b.push([o[0] + k * cell, o[1] + q]); }
      emitLine(a, 1, true); emitLine(b, 1, true);
    }
  }
  // legibility pools: the lattice parts under the ornament plane's text (a mask, never a painted blob)
  const gearSize0 = v.gearCap / 0.7, gearW0 = gearSize0 * 0.46;
  const ySide0 = v.H + (v.f * v.h) / v.Zc + 8;
  const pools = v.compact ? [
    [1920, v.gearY - v.gearCap * 0.5, gearW0 * 1.1, v.gearCap * 0.8],
    [1920, v.speedY - v.speedCap * 0.5, v.speedCap * 3.1, v.speedCap * 0.95],
  ] : [
    [1920, v.gearY - v.gearCap * 0.5, gearW0 * 1.1, v.gearCap * 0.8],
    [1920, v.speedY - v.speedCap * 0.5, v.speedCap * 2.9, v.speedCap * 0.95],
    [1920 - v.metricDx - 80, ySide0 + 2, 210, 110],
    [1920 + v.metricDx + 80, ySide0 + 2, 210, 110],
  ];
  push(`<mask id="part" maskUnits="userSpaceOnUse" x="0" y="0" width="3840" height="2160"><rect width="3840" height="2160" fill="#fff"/>`);
  for (const [cx, cy, rx, ry] of pools) push(`<ellipse cx="${f2(cx)}" cy="${f2(cy)}" rx="${f2(rx)}" ry="${f2(ry)}" fill="url(#pool)"/>`);
  push(`</mask>`);
  push(`<g clip-path="url(#env)">`);
  push(`<g id="lattice" fill="none" stroke="${INK}" stroke-width="${v.thread}" stroke-linecap="butt" mask="url(#part)">`);
  for (const l of lat) push(`<polyline points="${pts(l.p)}" stroke-opacity="${Math.min(0.42, 0.14 * l.a).toFixed(3)}"/>`);
  push(`</g>`);
  {
    const c = stage === 'limiter' ? WARN : lit ? '#CFE3FF' : PRIMARY;
    push(`<g fill="none" stroke="${c}" stroke-width="${(v.thread * 1.2).toFixed(1)}" stroke-linecap="butt" mask="url(#part)" style="mix-blend-mode:screen">`);
    for (const l of threads) push(`<polyline points="${pts(l.p)}" stroke-opacity="${Math.min(1, l.a * 0.95).toFixed(3)}"/>`);
    push('</g>');
  }
  if (gone > 0.01) {
    const { cx, cy, m } = ell;
    const glowCol = stage === 'limiter' ? WARN : PRIMARY;
    if (lit) {
      const G = stage === 'limiter' ? GLOW.limiter : GLOW.shift;
      push(`<radialGradient id="cupFill" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1">` + G.map(([o, a]) => `<stop offset="${o}" stop-color="${glowCol}" stop-opacity="${(a * gone).toFixed(3)}"/>`).join('') + `</radialGradient>`);
      push(`<linearGradient id="cupShade" gradientUnits="userSpaceOnUse" x1="0" y1="-1" x2="0" y2="1"><stop offset="0" stop-color="#000" stop-opacity="0"/><stop offset="0.4" stop-color="#000" stop-opacity="0.08"/><stop offset="0.75" stop-color="#000" stop-opacity="0.42"/><stop offset="1" stop-color="#000" stop-opacity="0.62"/></linearGradient>`);
      push(`<g mask="url(#part)"><circle r="1" fill="url(#cupFill)" transform="matrix(${m[0]} ${m[1]} ${m[2]} ${m[3]} ${1920 + cx} ${v.H + cy})"/><circle r="1" fill="url(#cupShade)" transform="matrix(${m[0]} ${m[1]} ${m[2]} ${m[3]} ${1920 + cx} ${v.H + cy})"/></g>`);
    }
    // the lit arc's pool on the sheet, both sides of the rim
    const f1 = lit ? Math.PI : Math.max(0.02, frNow) * Math.PI, gapC = tear ? Math.atan2(tdir[0], -tdir[1]) : 9, gapA = tear ? Math.asin(Math.min(0.95, (TW0 * 1.25) / v.s)) : 0;
    push(`<g mask="url(#part)" filter="url(#g16)">`);
    let run = [];
    const flushRun = () => { if (run.length > 1) push(`<polyline points="${pts(run)}" fill="none" stroke="${glowCol}" stroke-opacity="${((lit ? GLOW.pool[1] : GLOW.pool[0]) * gone).toFixed(3)}" stroke-width="${GLOW.width}" stroke-linecap="round"/>`); run = []; };
    for (let i = -90; i <= 90; i++) { const th = (f1 * i) / 90; if (Math.abs(th - gapC) < gapA) { flushRun(); continue; } const X = wcX + v.s * Math.sin(th), Z = wcZ - v.s * Math.cos(th); run.push(P(X, height(S, v, X, Z), Z)); }
    flushRun(); push('</g>');
  }
  if (lit) {
    const cupCol = stage === 'limiter' ? WARN : '#E3EEFF', cupGlow = stage === 'limiter' ? WARN : PRIMARY;
    push(`<g id="cupLight" fill="none" stroke="${cupCol}" stroke-linecap="round" mask="url(#part)">`);
    for (const l of cup) push(`<polyline points="${pts(l.p)}" stroke-width="3" stroke-opacity="${((stage === 'limiter' ? 0.72 : 0.80) * l.a).toFixed(3)}"/>`);
    push(`</g>`);
    push(`<g filter="url(#g6)" fill="none" stroke="${cupGlow}" stroke-linecap="round" mask="url(#part)">`);
    for (const l of cup) push(`<polyline points="${pts(l.p)}" stroke-width="7" stroke-opacity="${((stage === 'limiter' ? 0.34 : 0.46) * l.a).toFixed(3)}"/>`);
    push(`</g>`);
  }

  // ----- ring at rho = s on the surface -----
  const ringPt = (th) => { // th 0 = near point (toward driver), +pi = far point; right side = +
    const X = wcX + v.s * Math.sin(th);
    const Z = wcZ - v.s * Math.cos(th);
    return P(X, height(S, v, X, Z), Z);
  };
  const ringPath = (t0, t1, n = 90) => { const a = []; for (let i = 0; i <= n; i++) a.push(ringPt(t0 + ((t1 - t0) * i) / n)); return a; };
  const tearGap = (th) => {
    if (!tear) return false;
    // gap centred on the side point of the sliding side
    const c = Math.atan2(tdir[0], -tdir[1]);
    return Math.abs(th - c) < Math.asin(Math.min(0.95, (TW0 * 1.25) / v.s));
  };
  // the groove (unlit form): always present, dim (static cap <= 0.20)
  const groove = [];
  {
    let seg = [];
    for (let i = 0; i <= 360; i++) {
      const th = -Math.PI + (2 * Math.PI * i) / 360;
      if (tearGap(th)) { if (seg.length > 1) groove.push(seg); seg = []; continue; }
      seg.push(ringPt(th));
    }
    if (seg.length > 1) groove.push(seg);
  }
  const RW = v.rimW;                                        // channel width on screen: near, far (px)
  const widthAt = (Z) => { const zn = wcZ - v.s, zf = wcZ + v.s; const k = (1 / Z - 1 / zf) / (1 / zn - 1 / zf); return RW[1] + (RW[0] - RW[1]) * k; };
  {
    // half vector between the eye and the key (azimuth -135 deg on screen: up-left, behind the rim), in plan axes
    const el = Math.atan2(v.h, v.Zc), key = [(-Math.SQRT1_2), Math.SQRT1_2]; const kel = 38 * Math.PI / 180;
    const V = [0, -Math.cos(el), Math.sin(el)], L = [key[0] * Math.cos(kel), key[1] * Math.cos(kel), Math.sin(kel)];
    let H = [V[0] + L[0], V[1] + L[1], V[2] + L[2]]; const hl = Math.hypot(...H); H = H.map((q) => q / hl);
    const N = 240;
    const ringAt = (th, r) => { const X = wcX + r * Math.sin(th), Z = wcZ - r * Math.cos(th); return P(X, height(S, v, wcX + v.s * Math.sin(th), wcZ - v.s * Math.cos(th)), Z); };
    const lipSeg = (dr, w, lum, col = '#E9EDF2') => {
      for (let i = 0; i < N; i++) {
        const t0 = -Math.PI + (2 * Math.PI * i) / N, t1 = t0 + (2 * Math.PI) / N + 0.002, tm = (t0 + t1) / 2;
        if (tearGap(tm)) continue;
        const Z = wcZ - v.s * Math.cos(tm), off = (dr * widthAt(Z) * Z) / v.f * 0.5;
        const a = ringAt(t0, v.s + off), b = ringAt(t1, v.s + off);
        const o = lum(tm); if (o < 0.004) continue;
        push(`<line x1="${a[0].toFixed(2)}" y1="${a[1].toFixed(2)}" x2="${b[0].toFixed(2)}" y2="${b[1].toFixed(2)}" stroke="${col}" stroke-opacity="${o.toFixed(3)}" stroke-width="${Math.max(1.4, w * widthAt(Z) / RW[0]).toFixed(2)}"/>`);
      }
    };
    // the channel's body: dark steel, its floor black
    for (let i = 0; i < N; i++) {
      const t0 = -Math.PI + (2 * Math.PI * i) / N, t1 = t0 + (2 * Math.PI) / N + 0.004, tm = (t0 + t1) / 2;
      if (tearGap(tm)) continue;
      const Z = wcZ - v.s * Math.cos(tm), a = ringAt(t0, v.s), b = ringAt(t1, v.s);
      push(`<line x1="${a[0].toFixed(2)}" y1="${a[1].toFixed(2)}" x2="${b[0].toFixed(2)}" y2="${b[1].toFixed(2)}" stroke="#0B0C0E" stroke-width="${(widthAt(Z) + 1).toFixed(2)}"/>`);
    }
    // a lip is a small fillet: it mirrors the key where its turn direction is square to the half vector,
    // the outer lip on the side that leans to it, the inner lip across the well
    const spec = (th, sgn, sig) => {
      const tan = [Math.cos(th), Math.sin(th)], rad = [Math.sin(th), -Math.cos(th)];
      const a = H[0] * tan[0] + H[1] * tan[1], f = sgn * (H[0] * rad[0] + H[1] * rad[1]);
      return Math.exp(-(a * a) / (2 * sig * sig)) * Math.max(0, Math.min(1, 0.5 + f * 1.6));
    };
    const litAt = (th) => lit || Math.abs(th) / Math.PI < frNow;
    const lum = (sgn) => (th) => litAt(th) ? 0 : 0.30 + 0.10 * Math.max(0, sgn * -Math.cos(th)) + 0.45 * spec(th, sgn, 0.10) + 0.18 * spec(th, sgn, 0.32);
    lipSeg(0.86, 2.4, lum(1));
    lipSeg(-0.86, 2.4, lum(-1));
    const lipGlow = stage === 'limiter' ? '#FF9AA0' : lit ? '#CFE0FF' : '#7FB2FF';
    lipSeg(0.86, 2.0, (th) => (litAt(th) ? 0.55 : 0), lipGlow);
    lipSeg(-0.86, 2.0, (th) => (litAt(th) ? 0.55 : 0), lipGlow);
  }
  // red zone printed from the live shift_rpm to the limiter, both arms, outer lip (dim)
  const fS = revFrac(SHIFT_RPM);
  for (const sgn of [1, -1]) {
    const a = ringPath(sgn * fS * Math.PI, sgn * (Math.PI - 0.1), 20);
    push(`<polyline points="${pts(a)}" fill="none" stroke="${WARN}" stroke-opacity="${lit ? 0 : 0.42}" stroke-width="2.6"/>`);
  }
  // seats every 1000 rpm (unlit ticks), both arms
  for (let r = 1000; r <= LIM; r += 1000) {
    const fr = revFrac(r);
    if (fr < 0.03) continue;
    for (const sgn of [1, -1]) {
      const th = sgn * fr * Math.PI;
      if (tearGap(th)) continue;
      const c = ringPt(th);
      const X = wcX + v.s * 1.085 * Math.sin(th), Z = wcZ - v.s * 1.085 * Math.cos(th);
      const o = P(X, height(S, v, X, Z), Z);
      const X2 = wcX + v.s * 1.04 * Math.sin(th), Z2 = wcZ - v.s * 1.04 * Math.cos(th); const c2 = P(X2, height(S, v, X2, Z2), Z2);
      push(`<line x1="${f2(c2[0])}" y1="${f2(c2[1])}" x2="${f2(o[0])}" y2="${f2(o[1])}" stroke="${INK}" stroke-opacity="${r === 1000 * Math.round(SHIFT_RPM / 1000) ? 0.3 : 0.22}" stroke-width="3" stroke-linecap="round"/>`);
    }
  }
  // limiter mark at the far point: a notch across the groove (form, unlit)
  {
    const c = ringPt(Math.PI);
    // (the limiter jewel sits here; drawn with the fill)
  }

  // fill: two arms from the near point up both sides toward the far point (behind the gear)
  const fr = revFrac(st.rpm);
  // shift: violet, steady. limiter: the rim holds white-hot, steady (the lock picture); only the jewel strobes.
  const fillCol = lit ? SHIFT : PRIMARY, haloCol = stage === 'limiter' ? WARN : PRIMARY;
  const arms = [];
  for (const sgn of [1, -1]) {
    const t1 = lit ? Math.PI : fr * Math.PI;
    const n = Math.max(4, Math.round(220 * (t1 / Math.PI)));
    const segs = [];
    let seg = []; seg.sgn = sgn;
    for (let i = 0; i <= n; i++) {
      const th = sgn * (t1 * i) / n;
      if (tearGap(th)) { if (seg.length > 1) segs.push(seg); seg = []; seg.sgn = sgn; continue; }
      seg.push({ p: ringPt(th), t: (t1 * i) / n });
    }
    if (seg.length > 1) segs.push(seg);
    arms.push(...segs);
  }
  const gapEnds = tear ? (() => { const c = Math.atan2(tdir[0], -tdir[1]), g = Math.asin(Math.min(0.95, (TW0 * 1.25) / v.s)); return [c - g, c + g]; })() : [];
  const emberAt = (th) => gapEnds.reduce((m, e) => Math.max(m, Math.exp(-(((Math.abs(th) - e) * v.s) ** 2) / (2 * 26 * 26))), 0);
  const mix = (a, b, k) => { const h = (c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16)); const x = h(a), y = h(b); return '#' + x.map((q, i) => Math.round(q + (y[i] - q) * k).toString(16).padStart(2, '0')).join(''); };
  {
  }
  // glow halo (wide), then core with taper 9 px near -> 5 px far
  const bq = Math.max(0, Math.min(1, (st.rpm - STAGE1) / (SHIFT_RPM - STAGE1))), gather = stage === 'build' ? 0.35 + 0.65 * bq : 0;
  const live = mix('#8ABAFF', '#FFFFFF', 0.75 * gather);
  push(`<g filter="url(#g16)" mask="url(#part)">`);
  for (const a of arms) push(`<polyline points="${pts(a.map((q) => q.p))}" fill="none" stroke="${haloCol}" stroke-opacity="${lit ? 0.75 : 0.30 + 0.36 * gather}" stroke-width="${lit ? 24 : 14 + 8 * gather}" stroke-linecap="round"/>`);
  push(`</g>`);
  for (const a of arms) {
    for (let i = 0; i < a.length - 1; i++) {
      const t = a[i].t / Math.PI;
      const wpx = 0.60 * widthAt(v.Zc + S.wz - v.s * Math.cos(a[i].t));
      let col = fillCol;
      if (!lit && stage === 'build') {
        // build-up: the head third runs from primary to accent (brighter) — position + brightness
        const head = fr - t;
        col = mix(col, '#9BE1FF', Math.max(0, 1 - head / (0.20 + 0.45 * gather)));
      }
      if (tear && Math.sign(tear.side) === a.sgn) col = mix(col, CAUTION, Math.min(1, emberAt(a[i].t) * 1.1));
      push(`<line x1="${a[i].p[0].toFixed(2)}" y1="${a[i].p[1].toFixed(2)}" x2="${a[i + 1].p[0].toFixed(2)}" y2="${a[i + 1].p[1].toFixed(2)}" stroke="${col}" stroke-width="${wpx.toFixed(2)}" stroke-linecap="round"/>`);
    }
  }
  for (const a of arms) {
    // white-hot core line on the lit fill
    push(`<polyline points="${pts(a.map((q) => q.p))}" fill="none" stroke="${lit ? '#FFFFFF' : live}" stroke-opacity="${lit ? 0.72 : 1}" stroke-width="${(2.6 + 1.2 * gather).toFixed(2)}" stroke-linecap="round" stroke-linejoin="round"/>`);
  }
  // head beads (meniscus) at the fill tips, rest and build-up only
  if (!lit && fr > 0.02) {
    push(`<radialGradient id="beadL"><stop offset="0" stop-color="${live}"/><stop offset="0.52" stop-color="${live}"/><stop offset="0.7" stop-color="${mix(PRIMARY, '#9FD0FF', gather)}" stop-opacity="0.9"/><stop offset="1" stop-color="${PRIMARY}" stop-opacity="0"/></radialGradient>`);
    for (const sgn of [1, -1]) {
      const th = sgn * fr * Math.PI;
      if (tearGap(th)) continue;
      const p = ringPt(th);
      const r = stage === 'build' ? 9 + 2 * bq : 7;
      push(`<circle cx="${f2(p[0])}" cy="${f2(p[1])}" r="${r * 2.2}" fill="${stage === 'build' ? ACCENT : PRIMARY}" opacity="0.35" filter="url(#g6)"/>`);
      push(`<circle cx="${f2(p[0])}" cy="${f2(p[1])}" r="${(r * 1.45).toFixed(1)}" fill="url(#beadL)"/>`);
    }
  }
  // the limiter jewel: one lens seated on the rim at the far point, where the arms meet, under the gear.
  // Unlit in every other state (dark, #595959 rim: the form shows); on the limiter it is the only strobe
  // (10 Hz, white-hot on-frame, dark off-frame); its glow stays inside a 40 px box (RL13).
  {
    const j = ringPt(Math.PI);
    const jw = v.jewel[0], jh = v.jewel[1];
    const on = stage === 'limiter' && st.strobe;
    push(`<!-- limiter jewel ${jw}x${jh} px at ${f2(j[0])},${f2(j[1])}; glow box <= ${jw + 10} px -->`);
    push(`<ellipse cx="${f2(j[0])}" cy="${f2(j[1])}" rx="${jw / 2}" ry="${jh / 2}" fill="${on ? '#FFFFFF' : '#08080A'}" stroke="${on ? '#FFFFFF' : '#595959'}" stroke-width="2"/>`);
    if (on) {
      push(`<ellipse cx="${f2(j[0])}" cy="${f2(j[1])}" rx="${jw / 2 + 2}" ry="${jh / 2 + 2}" fill="#FFFFFF" opacity="0.8" filter="url(#g3)"/>`);
    } else {
      if (stage === 'limiter') {
        push(`<radialGradient id="jewelDim"><stop offset="0" stop-color="#8E8E8E"/><stop offset="0.6" stop-color="#666"/><stop offset="1" stop-color="#3A3A3A"/></radialGradient><ellipse cx="${f2(j[0])}" cy="${f2(j[1])}" rx="${jw / 2}" ry="${jh / 2}" fill="url(#jewelDim)" stroke="#D8D8D8" stroke-width="2"/>`);
      } else if (lit) {
        const hc = PRIMARY;
        push(`<linearGradient id="jewelEdge" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#fff" stop-opacity="0.95"/><stop offset="0.3" stop-color="${hc}" stop-opacity="0.55"/><stop offset="0.7" stop-color="${hc}" stop-opacity="0.55"/><stop offset="1" stop-color="#fff" stop-opacity="0.95"/></linearGradient><linearGradient id="jewelBelly" x1="0" y1="0" x2="0" y2="1"><stop offset="0.35" stop-color="${hc}" stop-opacity="0"/><stop offset="1" stop-color="${hc}" stop-opacity="0.6"/></linearGradient>`);
        push(`<ellipse cx="${f2(j[0])}" cy="${f2(j[1])}" rx="${jw / 2 - 1}" ry="${jh / 2 - 1}" fill="url(#jewelBelly)" stroke="url(#jewelEdge)" stroke-width="2.4"/>`);
      }
      // a cold glint on the unlit lens so it reads as glass-in-a-seat, not a hole
      push(`<ellipse cx="${f2(j[0] - jw * 0.18)}" cy="${f2(j[1] - jh * 0.2)}" rx="${jw * 0.16}" ry="${jh * 0.12}" fill="#FFFFFF" opacity="0.28"/>`);
    }
  }

  // tear: frayed amber thread ends along the wedge edges and the ring gap caps
  if (tear) {
    // the rift's two lips: the retracted cloth edge, lit amber (caution), wide glow so it reads at glance
    const lips = [[], []];
    for (let u = -0.3 * v.s; u <= TLr; u += 4) {
      const o = riftFrame(wcX + tdir[0] * (v.s + u), wcZ + tdir[1] * (v.s + u));
      const hw = o.hw;
      if (hw <= 0) continue;
      lips.forEach((lip, i) => {
        const sg = i ? 1 : -1;
        // a torn edge, not a drawn one: irregular saw-tooth along the lip
        const jag = 0.22 * TW0 * (Math.abs(((u / 23 + (i ? 0.37 : 0.81) + 0.5 * Math.sin(u / 41 + i)) % 1) - 0.5) * 2 - 0.5) * Math.min(1, hw / (0.4 * TW0));
        const w = sg * (hw * 1.45 + jag);
        const X = o.ox + tdir[0] * u - tdir[1] * w, Z = o.oz + tdir[1] * u + tdir[0] * w;
        lip.push(P(X, height(S, v, X, Z), Z));
      });
    }
    // the dark rift itself (true black, the hole in the floor)
    const poly = lips[0].concat(lips[1].slice().reverse());
    push(`<g mask="url(#part)">`); push(`<polygon points="${pts(poly)}" fill="#000"/>`); push(`</g>`);
    push(`<g mask="url(#part)">`);
    push(`<polygon points="${pts(poly)}" fill="${CAUTION}" fill-opacity="0.20" filter="url(#g16)"/>`);
    push(`<g fill="none" stroke-linecap="butt">`);
    for (const l of embers) push(`<polyline points="${pts(l.p)}" stroke="${CAUTION}" stroke-width="7" stroke-opacity="${(0.30 * l.a).toFixed(3)}"/>`);
    for (const l of embers) push(`<polyline points="${pts(l.p)}" stroke="${CAUTION}" stroke-width="3" stroke-opacity="${Math.min(1, 1.25 * l.a).toFixed(3)}"/>`);
    for (const l of embers) if (l.a > 0.5) push(`<polyline points="${pts(l.p)}" stroke="#FFF3D6" stroke-width="2" stroke-opacity="${((l.a - 0.5) * 1.9).toFixed(3)}"/>`);
    push('</g>');
    // the cut threads' tails: they fall into the hole, hottest at the tip
    cutEnds.forEach((c, k) => {
      if (c.a < 0.02) return;
      // every tail points into the hole: the far lip's fall in, the near lip's reach over it
      const q = [], len = 24 * (0.72 + 0.62 * ((k * 0.618) % 1)), drop = len * (0.62 - 0.55 * c.dz) * (v.h / v.Zc) / 0.352, side = len * 0.35 * Math.sin(k * 2.4);
      for (let i = 0; i <= 6; i++) { const t = i / 6, X = c.X + c.dx * len * t - c.dz * side * t * t, Z = c.Z + c.dz * len * t + c.dx * side * t * t; q.push(P(X, height(S, v, c.X, c.Z) - drop * t * t, Z)); }
      push(`<g opacity="${c.a.toFixed(3)}">`);
      push(`<polyline points="${pts(q)}" fill="none" stroke="${CAUTION}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>`);
      push(`<polyline points="${pts(q.slice(3))}" fill="none" stroke="#FFF3D6" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>`);
      push(`<circle cx="${f2(q[6][0])}" cy="${f2(q[6][1])}" r="7" fill="${CAUTION}" fill-opacity="0.5" filter="url(#g3)"/>`);
      push('</g>');
    });
    push('</g>');
    // ring gap caps
    const c = Math.atan2(tdir[0], -tdir[1]);
    const ga = Math.asin(Math.min(0.95, (TW0 * 1.25) / v.s));
    for (const e of [-1, 1]) {
      const p = ringPt(c + e * ga);
      const wpx = 0.34 * widthAt(wcZ - v.s * Math.cos(c + e * ga));
      push(`<circle cx="${f2(p[0])}" cy="${f2(p[1])}" r="17" fill="${CAUTION}" opacity="0.55" filter="url(#g6)"/>`);
      push(`<circle cx="${f2(p[0])}" cy="${f2(p[1])}" r="${(wpx * 1.25).toFixed(1)}" fill="${CAUTION}"/>`);
      push(`<circle cx="${f2(p[0])}" cy="${f2(p[1])}" r="${(wpx * 0.8).toFixed(1)}" fill="#FFF3D6"/>`);
    }
  }

  // ----- β chevron on the floor at the ball's contact point -----
  const ballPlan = [0, v.Zc];
  const bY = height(S, v, ballPlan[0], ballPlan[1]);
  const contact = P(ballPlan[0], bY, ballPlan[1]);
  const slideT = Math.max(0, Math.min(1, (Math.abs(st.beta) - 2) / 4)), slideA = slideT * slideT * (3 - 2 * slideT);
  if (st.mph > 11 && slideA > 0) {
    const b = (st.beta * Math.PI) / 180;
    const [L0, L, back, wide] = vname === 'hood' ? [120, 300, 60, 34] : [110, 240, 42, 26];
    const tip = [Math.sin(b) * L, v.Zc + Math.cos(b) * L];
    const tipP = P(tip[0], height(S, v, tip[0], tip[1]), tip[1]);
    const base = [Math.sin(b) * L0, v.Zc + Math.cos(b) * L0];
    const baseP = P(base[0], height(S, v, base[0], base[1]), base[1]);
    const col = Math.abs(st.beta) > 6 ? CAUTION : INK;
    push(`<line x1="${f2(baseP[0])}" y1="${f2(baseP[1])}" x2="${f2(tipP[0])}" y2="${f2(tipP[1])}" stroke="${col}" stroke-opacity="${(0.9 * slideA).toFixed(3)}" stroke-width="3.4" stroke-linecap="round"/>`);
    const side = [Math.cos(b) * wide, -Math.sin(b) * wide];
    const l1 = [tip[0] - Math.sin(b) * back + side[0], tip[1] - Math.cos(b) * back + side[1]];
    const l2 = [tip[0] - Math.sin(b) * back - side[0], tip[1] - Math.cos(b) * back - side[1]];
    const p1 = P(l1[0], height(S, v, l1[0], l1[1]), l1[1]);
    const p2 = P(l2[0], height(S, v, l2[0], l2[1]), l2[1]);
    push(`<polyline points="${pts([p1, tipP, p2])}" fill="none" stroke="${col}" stroke-opacity="${(0.9 * slideA).toFixed(3)}" stroke-width="3.4" stroke-linejoin="round" stroke-linecap="round"/>`);
  }

  // ----- the ball: polished steel bearing on the slope -----
  const R = v.ball;
  const bc = [contact[0], contact[1] - R * 0.92];
  push(`<ellipse cx="${f2(contact[0] + R * 0.42)}" cy="${f2(contact[1] + R * 0.14)}" rx="${R * 1.9}" ry="${R * 0.56}" fill="url(#ballShadow)"/>`);
  push(`<ellipse cx="${f2(contact[0])}" cy="${f2(contact[1] + 1)}" rx="${R * 1.05}" ry="${R * 0.30}" fill="url(#ballShadow)"/>`);
  push(`<circle cx="${f2(bc[0])}" cy="${f2(bc[1])}" r="${R}" fill="url(#ballBody)"/>`);
  push(`<clipPath id="ballClip"><circle cx="${f2(bc[0])}" cy="${f2(bc[1])}" r="${R - 0.5}"/></clipPath>`);
  push(`<g clip-path="url(#ballClip)">`);
  push(`<ellipse cx="${f2(bc[0])}" cy="${f2(bc[1] - R * 0.35)}" rx="${R * 0.95}" ry="${R * 0.62}" fill="url(#ballSky)"/>`);
  // the lit bowl fills the lower half, dark again at the foot where the ball shades itself
  {
    const gc = stage === 'limiter' ? WARN : tear ? CAUTION : PRIMARY, k = lit ? 0.92 : 0.16 + 0.30 * frNow + 0.2 * gather;
    push(`<linearGradient id="bowl" gradientUnits="userSpaceOnUse" x1="0" y1="${f2(bc[1] + R * 0.1)}" x2="0" y2="${f2(bc[1] + R)}"><stop offset="0" stop-color="${gc}" stop-opacity="0"/><stop offset="0.28" stop-color="${gc}" stop-opacity="${k.toFixed(3)}"/><stop offset="0.7" stop-color="${gc}" stop-opacity="${(k * 0.5).toFixed(3)}"/><stop offset="1" stop-color="#000" stop-opacity="0.6"/></linearGradient>`);
    push(`<path d="M ${f2(bc[0] - R)} ${f2(bc[1] + R * 0.12)} Q ${f2(bc[0])} ${f2(bc[1] + R * 0.72)} ${f2(bc[0] + R)} ${f2(bc[1] + R * 0.12)} L ${f2(bc[0] + R)} ${f2(bc[1] + R)} L ${f2(bc[0] - R)} ${f2(bc[1] + R)} Z" fill="url(#bowl)"/>`);
  }
  // reflection of the lit ring on the lower hemisphere
  const refl = stage === 'limiter' ? '#FF8A90' : lit ? SHIFT : (tear ? CAUTION : PRIMARY);
  push(`<path d="M ${f2(bc[0] - R * 0.92)} ${f2(bc[1] + R * 0.18)} Q ${f2(bc[0])} ${f2(bc[1] + R * 0.78)} ${f2(bc[0] + R * 0.92)} ${f2(bc[1] + R * 0.18)}" fill="none" stroke="${refl}" stroke-width="${(R * 0.16).toFixed(1)}" stroke-opacity="0.85"/>`);
  // lattice reflected (fine lines, curved)
  for (let i = -3; i <= 3; i++) push(`<path d="M ${f2(bc[0] + i * R * 0.24)} ${f2(bc[1] + R * 0.05)} Q ${f2(bc[0] + i * R * 0.3)} ${f2(bc[1] + R * 0.6)} ${f2(bc[0] + i * R * 0.2)} ${f2(bc[1] + R)}" fill="none" stroke="${INK}" stroke-opacity="0.12" stroke-width="1"/>`);
  push(`</g>`);
  push(`<ellipse cx="${f2(bc[0] - R * 0.34)}" cy="${f2(bc[1] - R * 0.46)}" rx="${R * 0.22}" ry="${R * 0.12}" transform="rotate(-28 ${f2(bc[0] - R * 0.34)} ${f2(bc[1] - R * 0.46)})" fill="#FFFFFF" opacity="0.95"/>`);
  push(`<circle cx="${f2(bc[0])}" cy="${f2(bc[1])}" r="${R - 0.5}" fill="none" stroke="#FFFFFF" stroke-opacity="0.35" stroke-width="1"/>`);
  push(`</g>`); // end env clip

  // ----- ornament plane (screen-fixed): legibility pools, gear, speed -----
  const gearSize = v.gearCap / 0.7;
  const gearCol = st.gear === 'R' ? WARN : (lit ? SHIFT : INK);
  const gearW = gearSize * 0.46;
  push(`<g id="ornaments">`);
  // contact shadow of the gear on the floor (the far wall), proves the plane is above the floor
  if (lit) push(`<g mask="url(#underTop)">`);
  if (lit) for (const [f, o, w] of [['g40', 0.55, 26], ['g16', 0.85, 10]]) push(`<text x="1920" y="${v.gearY}" text-anchor="middle" font-family="Saira Condensed" font-weight="800" font-size="${f2(gearSize)}" fill="${haloCol}" stroke="${haloCol}" stroke-width="${w}" stroke-linejoin="round" opacity="${o}" filter="url(#${f})">${st.gear}</text>`);
  if (lit) push(`</g>`);
  push(`<text x="1920" y="${v.gearY}" text-anchor="middle" font-family="Saira Condensed" font-weight="800" font-size="${f2(gearSize)}" fill="${gearCol}" stroke="#000" stroke-opacity="${opt.daylight ? 0.9 : 0}" stroke-width="${opt.daylight ? 6 : 0}" paint-order="stroke">${st.gear}</text>`);
  // speed: tabular, ghost 8s, Saira Light
  const spSize = v.speedCap / 0.7;
  const digits = String(st.mph);
  const adv = spSize * 0.6;
  const cells = 3;
  const sx0 = 1920 - (cells * adv) / 2, pair = digits.length < cells ? -((cells - digits.length) * adv) / 2 : 0;
  for (let i = 0; i < cells; i++) {
    const cx = sx0 + pair + adv * (i + 0.5);
    const d = digits.padStart(cells, ' ')[i];
    if (d !== ' ') push(`<text x="${f2(cx)}" y="${v.speedY}" text-anchor="middle" font-family="Saira" font-weight="${v.compact ? 500 : 300}" font-size="${f2(spSize)}" fill="${INK}" stroke="#000" stroke-opacity="${opt.daylight ? 0.9 : 0}" stroke-width="${opt.daylight ? 5 : 0}" paint-order="stroke">${d}</text>`);
  }
  push(`<text x="${f2(sx0 + cells * adv + pair + 14)}" y="${v.speedY}" font-family="Saira Condensed" font-weight="700" font-size="${f2((v.compact ? 50 : 36) / 0.7)}" letter-spacing="3" fill="${GREY}" stroke="#000" stroke-opacity="${opt.daylight ? 0.9 : 0}" stroke-width="${opt.daylight ? 4 : 0}" paint-order="stroke">MPH</text>`);
  push(`</g>`);

  // ----- secondary figures: ornament plane, flanking the well at the ring's side height -----
  const ySide = v.H + (v.f * v.h) / v.Zc + 8;
  const dx = v.metricDx;
  function metric(x, anchor, label, value) {
    const fs = 44 / 0.7;
    const lx = anchor === 'end' ? x - 150 : x + 150;
    let s = '';
    const k = opt.daylight ? ` stroke="#000" stroke-opacity="0.9" stroke-width="4" paint-order="stroke"` : '';
    s += `<text x="${f2(x)}" y="${f2(ySide)}" text-anchor="${anchor}" font-family="Saira Condensed" font-weight="600" font-size="${f2(fs)}" fill="${INK}"${k}>${value}</text>`;
    s += `<text x="${f2(x)}" y="${f2(ySide + 43)}" text-anchor="${anchor}" font-family="Saira Condensed" font-weight="700" font-size="${f2(27 / 0.7)}" letter-spacing="1.6" fill="${GREY}"${k}>${label}</text>`;
    return s;
  }
  if (!v.compact && st.boost > 0.5) push(metric(1920 - dx, 'end', 'BOOST PSI', st.boost.toFixed(1)));
  if (!v.compact) push(metric(1920 + dx, 'start', `LAP ${st.lapNo || 3}`, st.lap));

  // ----- logo zone: ornament plane, top right of the envelope, dim, on no working element -----
  const lz = 54;
  push(`<filter id="toInk"><feColorMatrix type="matrix" values="0 0 0 0 0.957  0 0 0 0 0.969  0 0 0 0 0.984  0 0 0 1 0"/></filter>`);
  push(`<image href="data:image/svg+xml;base64,${LOGO}" x="${v.compact ? EX + ew - 340 - 60 : EX + ew - 250 - 40}" y="${EY + (v.compact ? 44 : 40)}" width="${v.compact ? 340 : 250}" height="${v.compact ? 25 : 17}" opacity="${opt.daylight ? 0.6 : 0.42}" filter="${opt.daylight ? '' : 'url(#toInk)'}" preserveAspectRatio="xMidYMid meet"/>`);

  if (opt.guides) {
    push(`<rect x="${EX}" y="${EY}" width="${ew}" height="${eh}" fill="none" stroke="#FF00FF" stroke-opacity="0.35" stroke-width="2" stroke-dasharray="12 8"/>`);
  }
  push(`</svg>`);
  return out.join('\n');
}

const manifest = [];
for (const vname of Object.keys(VIEWS)) {
  for (const st of STATES) {
    const name = `R22_${vname === 'cockpit' ? 'C' : vname === 'hood' ? 'H' : 'K'}_${st.id}`;
    fs.writeFileSync(path.join(OUT, name + '.svg'), frame(vname, st));
    manifest.push([name, st.label, vname]);
  }
  if (vname === 'hood') {
    const st = STATES[0];
    const name = 'R22_H_A_rest_cruise_daylight';
    fs.writeFileSync(path.join(OUT, name + '.svg'), frame(vname, st, { daylight: true }));
    manifest.push([name, 'A · cruise over a flat bright bonnet (#B9BEC4), keylines on', vname]);
  }
}
fs.writeFileSync(path.join(OUT, 'manifest.json'), JSON.stringify(manifest, null, 1));
console.log('wrote', manifest.length, 'frames');
