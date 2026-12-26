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
const VIEWS = {
  cockpit: {
    anchor: [1920, 1835], env: [-720, -320, 1440, 560],
    H: 1470, f: 835, h: 500, Zc: 1420, s: 330,
    gearCap: 176, gearY: 1722, speedCap: 84, speedY: 2040, ball: 26, jewel: [32, 20],
    reach: 1500, dissolve: 100, cell: 36, metricDx: 330, rift: -0.82, thread: 2, rimW: [15, 7.5],
  },
  hood: {
    anchor: [1920, 1760], env: [-880, -220, 1760, 400],
    H: 1556, f: 980, h: 240, Zc: 1560, s: 360,
    gearCap: 150, gearY: 1706, speedCap: 84, speedY: 1920, ball: 20, jewel: [30, 16],
    reach: 1500, dissolve: 90, cell: 36, metricDx: 360, rift: -1.12, thread: 2, rimW: [15, 7.5],
  },
  compact: {
    anchor: [1920, 1835], env: [-600, -270, 1200, 540], compact: true,
    H: 1512, f: 835, h: 500, Zc: 1420, s: 330,
    gearCap: 168, gearY: 1764, speedCap: 88, speedY: 2076, ball: 28, jewel: [34, 22],
    reach: 1300, dissolve: 80, cell: 54, metricDx: 330, rift: -0.82, thread: 3, rimW: [18, 9],
  },
};

// The road's lane: half its width (floor units), edge line (px at the ball), [fill, edge] opacity ahead and behind,
// and how many px under the horizon it fades in.
// The bed covers the threads under the lane, so the lane reads the same on the dark sheet and in a lit cup.
// Printed text: INK at 0.49 over black as one solid grey (luminance 0.19, under the 0.20 cap), so no thread shows through it.
const GREY = "#78797B";
const ROAD = { half: 26, edge: 3.2, bed: [0.86, 0.5], ahead: [0.50, 1], behind: [0.13, 0.42], dissolve: 24 };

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
  const mag = Math.min(1.65, Math.hypot(glat, glong));
  const D = Math.min(64 * k, 48 * k + 16 * k * mag);
  // felt force = -a: braking (glong<0) slides the well ahead (+Z); right turn felt left (glat>0 -> well to -X).
  const sc = 0.5 * v.s; // half a sigma per g
  const g = Math.min(1, 1.65 / Math.max(1e-6, Math.hypot(glat, glong)));
  return { D, wx: -glat * sc * g, wz: -glong * sc * g };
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
  { id: 'G1_parallax_rest', label: 'G1 · parallax proof, t = 0 (0 g)', rpm: 6000, gear: '5', mph: 67, glat: 0, glong: 0, boost: 12.0, lap: '1:42.6', flow: 0.0, beta: 0, proof: 0 },
  { id: 'G2_parallax_1g', label: 'G2 · parallax proof, t = +1/6 s (1 g right turn)', rpm: 6000, gear: '5', mph: 67, glat: 1.0, glong: 0, boost: 12.0, lap: '1:42.6', flow: 0.0 + (30 * (1 / 6)) / 4, beta: 0, proof: 1 },
];

// The road, laid on the cloth. Ahead (dir 1): 1.5 s of travel at this speed and yaw rate, then straight on
// as the sheet's own geodesic, to its horizon. It never predicts a turn past 80 degrees. Behind (dir -1):
// the last 1.1 s. Each point is [x, z, distance (u)].
const AHEAD = 1.5, BEHIND = 1.1, MOST = 1.4;
function roadOf(v, S, st, dir) {
  const V = st.mph * 0.44704;
  if (V < 1) return [];
  const cellM = (V + 8) / 10;                                          // metres per cell: grows smoothly with speed, so the lines never pass faster than 10 a second
  const upm = v.cell / cellM;
  const kappa = (st.glat * 9.80665) / Math.max(V, 3) ** 2;        // 1/m, + bends right
  const back = dir < 0; const k0 = (back ? 1 : -1) * kappa / upm;     // geodesic curvature, + bends left; a curve run backwards bends the other way
  const hold = back ? Infinity : Math.min(AHEAD * V * upm, (MOST - Math.min(MOST, Math.abs(st.beta * Math.PI / 180))) / Math.max(1e-9, Math.abs(k0)));
  const ease = 0.35 * hold;                                            // the turn unwinds, so its end shows no kink
  const kgAt = (d) => { if (back) return k0; const t = Math.max(0, Math.min(1, (hold + ease - d) / (2 * ease || 1))); return k0 * t * t * (3 - 2 * t); };
  const L = back ? BEHIND * V * upm : 2 * v.reach, n = 96, h = L / n, s2 = v.s * v.s;
  const cx = S.wx, cz = v.Zc + S.wz;
  const der = ([x, z, tx, tz], d) => {
    const kg = kgAt(d);
    const dx = x - cx, dz = z - cz, e = S.D * Math.exp(-(dx * dx + dz * dz) / (2 * s2));
    const Fx = (e * dx) / s2, Fz = (e * dz) / s2;
    const Fxx = (e / s2) * (1 - (dx * dx) / s2), Fzz = (e / s2) * (1 - (dz * dz) / s2), Fxz = (-e * dx * dz) / (s2 * s2);
    const W2 = 1 + Fx * Fx + Fz * Fz, W = Math.sqrt(W2);
    const Q = Fxx * tx * tx + 2 * Fxz * tx * tz + Fzz * tz * tz, u = Fx * tx + Fz * tz;
    return [tx, tz, (-Fx * Q) / W2 + (kg * (-Fz * u - tz)) / W, (-Fz * Q) / W2 + (kg * (tx + Fx * u)) / W];
  };
  const b = (st.beta * Math.PI) / 180;
  // unit speed on the surface at the start
  let y = [0, v.Zc, (back ? -1 : 1) * Math.sin(b), (back ? -1 : 1) * Math.cos(b)];
  { const dx = y[0] - cx, dz = y[1] - cz, e = S.D * Math.exp(-(dx * dx + dz * dz) / (2 * s2)); const u = ((e * dx) / s2) * y[2] + ((e * dz) / s2) * y[3]; const k = 1 / Math.sqrt(1 + u * u); y[2] *= k; y[3] *= k; }
  const out = [[y[0], y[1], 0]];
  const ax = (a, b, k) => a.map((q, i) => q + b[i] * k);
  for (let i = 1; i <= n; i++) {
    const d = (i - 1) * h, k1 = der(y, d), k2 = der(ax(y, k1, h / 2), d + h / 2), k3 = der(ax(y, k2, h / 2), d + h / 2), k4 = der(ax(y, k3, h), d + h);
    y = y.map((q, j) => q + (h / 6) * (k1[j] + 2 * k2[j] + 2 * k3[j] + k4[j]));
    out.push([y[0], y[1], i * h]);
  }
  out.L = L;
  return out;
}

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
<radialGradient id="pool"><stop offset="0" stop-color="#000" stop-opacity="1"/><stop offset="0.55" stop-color="#000" stop-opacity="0.92"/><stop offset="1" stop-color="#000" stop-opacity="0"/></radialGradient>
<radialGradient id="ballBody" cx="0.5" cy="0.5" r="0.5">
 <stop offset="0" stop-color="#2A2F36"/><stop offset="0.62" stop-color="#14171B"/><stop offset="0.9" stop-color="#3A414A"/><stop offset="1" stop-color="#7A848F"/></radialGradient>
<linearGradient id="ballSky" x1="0" y1="0" x2="0" y2="1">
 <stop offset="0" stop-color="#DDE6F0" stop-opacity="0.85"/><stop offset="0.38" stop-color="#9AA6B3" stop-opacity="0.55"/><stop offset="0.5" stop-color="#000" stop-opacity="0"/></linearGradient>
<radialGradient id="beadP"><stop offset="0" stop-color="#fff"/><stop offset="0.45" stop-color="#fff"/><stop offset="0.72" stop-color="#9FD0FF" stop-opacity="0.95"/><stop offset="1" stop-color="#3D8BFF" stop-opacity="0"/></radialGradient>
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
  const alphaAt = (Z, y) => {
    // dissolve over v.dissolve px below yFar (smoothstep)
    const t = Math.max(0, Math.min(1, (y - yFar) / v.dissolve));
    return t * t * (3 - 2 * t);
  };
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
  const threads = [], embers = [];
  const riftDist = (X, Z) => {
    const r = riftFrame(X, Z), U = [-0.35 * v.s, TLr];
    const uc = Math.max(U[0], Math.min(U[1], r.u));
    const hw = TW0 * Math.max(0, Math.min(1, (uc + 0.35 * v.s) / (0.35 * v.s))) * (1 - Math.max(0, uc) / TLr) * 1.40;
    return Math.hypot(r.u - uc, Math.max(0, Math.abs(r.w) - hw));
  };
  const strand = (list, prev, p, a) => { const q = Math.round(a * 24) / 24, L = list[list.length - 1]; if (L && L.open && L.a === q) L.p.push(p); else list.push({ a: q, p: [prev, p], open: true }); };
  const close = (list) => { if (list.length) list[list.length - 1].open = false; };
  function emitLine(sample) {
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
      const a = alphaAt(Z, p[1]) * shade(X, Z) * sideAt(p[0], p[1]);
      if (tear) {
        const d = prevXZ ? [X0 - prevXZ[0], Z0 - prevXZ[1]] : [0, 0], l = Math.hypot(d[0], d[1]) || 1;
        if (torn && !prevTorn && prevP) cutEnds.push({ X: prevR[0], Z: prevR[1], dx: d[0] / l, dz: d[1] / l });
        if (!torn && prevTorn) cutEnds.push({ X, Z, dx: -d[0] / l, dz: -d[1] / l });
        prevXZ = [X0, Z0]; prevR = [X, Z];
        const g = torn ? 0 : alphaAt(Z, p[1]) * sideAt(p[0], p[1]) / (1 + (riftDist(X, Z) / 20) ** 2);
        if (prevE && g > 0.02) strand(embers, prevE, p, g); else close(embers);
        prevE = torn ? null : p;
      }
      prevTorn = torn; prevP = torn ? null : p;
      if (a <= 0.02 || torn) { flush(); flushCup(); prevT = null; if (threads.length) threads[threads.length - 1].open = false; continue; }
      const bucket = Math.round(a * 8) / 8;
      if (!cur || cur.a !== bucket) { const last = cur && cur.p[cur.p.length - 1]; flush(); cur = { a: bucket, p: last ? [last] : [] }; }
      cur.p.push(p);
      const e = rimLight(X, Z) * alphaAt(Z, p[1]) * sideAt(p[0], p[1]);
      if (prevT && e > 0.012) { const q = Math.round(e * 24) / 24; const L = threads[threads.length - 1]; if (L && L.open && L.a === q) L.p.push(p); else threads.push({ a: q, p: [prevT, p], open: true }); } else if (threads.length) threads[threads.length - 1].open = false;
      prevT = p;
      const rho = Math.hypot(X - wcX, Z - wcZ);
      if (lit && rho < v.s) { if (!curCup) curCup = { p: [] }; curCup.p.push(p); } else flushCup();
    }
    flush(); flushCup();
  }
  const Xspan = 1100 * (Zfar / Znear);
  // lines of constant Z (cross lines), flowing toward the driver
  for (let k = -2; Znear + k * cell < Zfar + cell; k++) {
    const Z = Znear + k * cell + phase;
    const s = [];
    for (let X = -Xspan; X <= Xspan; X += 8) s.push([X, Z]);
    emitLine(s);
  }
  // lines of constant X (rails), rotated? keep axis-aligned to velocity (no rotation on the board)
  const xoff = st.proof ? 0 : 0;
  for (let X = -Math.ceil(Xspan / cell) * cell + xoff; X <= Xspan; X += cell) {
    const s = [];
    for (let Z = Znear * 0.98; Z <= Zfar; Z += 6) s.push([X, Z]);
    emitLine(s);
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
    [1920 - v.metricDx - 140, ySide0 + 2, 230, 105],
    [1920 + v.metricDx + 140, ySide0 + 2, 230, 105],
  ];
  push(`<mask id="part" maskUnits="userSpaceOnUse" x="0" y="0" width="3840" height="2160"><rect width="3840" height="2160" fill="#fff"/>`);
  for (const [cx, cy, rx, ry] of pools) push(`<ellipse cx="${f2(cx)}" cy="${f2(cy)}" rx="${f2(rx)}" ry="${f2(ry)}" fill="url(#pool)"/>`);
  push(`</mask>`);
  // the road runs closer to the gear than the threads do before it fades behind it
  push(`<mask id="partRoad" maskUnits="userSpaceOnUse" x="0" y="0" width="3840" height="2160"><rect width="3840" height="2160" fill="#fff"/>`);
  pools.forEach(([cx, cy, rx, ry], i) => push(`<ellipse cx="${f2(cx)}" cy="${f2(cy)}" rx="${f2(i ? rx : gearW0 * 0.62)}" ry="${f2(i ? ry : v.gearCap * 0.58)}" fill="url(#pool)"/>`));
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
  if (lit) {
    const cupCol = stage === 'limiter' ? WARN : '#E3EEFF', cupGlow = stage === 'limiter' ? WARN : PRIMARY;
    push(`<g id="cupLight" fill="none" stroke="${cupCol}" stroke-linecap="round" mask="url(#part)">`);
    for (const l of cup) push(`<polyline points="${pts(l.p)}" stroke-width="3" stroke-opacity="${stage === 'limiter' ? 0.72 : 0.80}"/>`);
    push(`</g>`);
    push(`<g filter="url(#g6)" fill="none" stroke="${cupGlow}" stroke-linecap="round" mask="url(#part)">`);
    for (const l of cup) push(`<polyline points="${pts(l.p)}" stroke-width="7" stroke-opacity="${stage === 'limiter' ? 0.34 : 0.46}"/>`);
    push(`</g>`);
  }

  // ----- the road: a lane of light on the cloth, from the horizon to the ball and 1.1 s behind it -----
  {
    push('<g mask="url(#partRoad)">');
    const sm = (k) => { k = Math.max(0, Math.min(1, k)); return k * k * (3 - 2 * k); };
    for (const dir of [-1, 1]) {
      const road = roadOf(v, S, st, dir); if (!road.length) continue;
      const edge = road.map((q, i) => {
        const a = road[Math.max(0, i - 1)], b = road[Math.min(road.length - 1, i + 1)], dx = b[0] - a[0], dz = b[1] - a[1], l = Math.hypot(dx, dz) || 1;
        return [-1, 1].map((e) => { const x = q[0] + (e * dz * ROAD.half) / l, z = q[1] - (e * dx * ROAD.half) / l; return [...P(x, height(S, v, x, z), z), z]; });
      });
      const [fill, line] = dir < 0 ? ROAD.behind : ROAD.ahead, lane = [];
      for (let i = 0; i + 1 < edge.length; i++) {
        const [a, b] = edge[i], [c, d] = edge[i + 1];
        if (Math.min(a[2], b[2], c[2], d[2]) < 0.5 * v.Zc || c[2] > Zfar) break;
        if (inTear(road[i][0], road[i][1])) continue;
        const y = (a[1] + b[1]) / 2, x = (a[0] + b[0]) / 2;
        const f = (dir < 0 ? sm((road.L - road[i][2]) / road.L) : sm((y - yFar) / ROAD.dissolve)) * sideAt(x, y); if (f < 0.01) continue;
        push(`<polygon points="${pts([a, c, d, b])}" fill="#000" fill-opacity="${(ROAD.bed[dir < 0 ? 1 : 0] * f).toFixed(3)}" shape-rendering="crispEdges"/>`);
        lane.push(`<polygon points="${pts([a, c, d, b])}" fill="${ACCENT}" fill-opacity="${(fill * f).toFixed(3)}" shape-rendering="crispEdges"/>`);
        for (const [m, q] of [[a, c], [b, d]]) lane.push(`<line x1="${m[0].toFixed(2)}" y1="${m[1].toFixed(2)}" x2="${q[0].toFixed(2)}" y2="${q[1].toFixed(2)}" stroke="${ACCENT}" stroke-opacity="${(line * f).toFixed(3)}" stroke-width="${(ROAD.edge * v.Zc / m[2]).toFixed(2)}"/>`);
      }
      out.push(...lane);
    }
    push('</g>');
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
    const lipSeg = (dr, w, lum) => {
      for (let i = 0; i < N; i++) {
        const t0 = -Math.PI + (2 * Math.PI * i) / N, t1 = t0 + (2 * Math.PI) / N + 0.002, tm = (t0 + t1) / 2;
        if (tearGap(tm)) continue;
        const Z = wcZ - v.s * Math.cos(tm), off = (dr * widthAt(Z) * Z) / v.f * 0.5;
        const a = ringAt(t0, v.s + off), b = ringAt(t1, v.s + off);
        const o = lum(tm); if (o < 0.004) continue;
        push(`<line x1="${a[0].toFixed(2)}" y1="${a[1].toFixed(2)}" x2="${b[0].toFixed(2)}" y2="${b[1].toFixed(2)}" stroke="#E9EDF2" stroke-opacity="${o.toFixed(3)}" stroke-width="${(w * widthAt(Z) / RW[0]).toFixed(2)}"/>`);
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
    const lum = (sgn) => (th) => 0.11 + 0.10 * Math.max(0, sgn * -Math.cos(th)) + 0.62 * spec(th, sgn, 0.10) + 0.22 * spec(th, sgn, 0.32);
    lipSeg(0.86, 2.4, lum(1));
    lipSeg(-0.86, 2.4, lum(-1));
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
    const n = Math.max(4, Math.round(120 * (t1 / Math.PI)));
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
  push(`<g filter="url(#g16)">`);
  for (const a of arms) push(`<polyline points="${pts(a.map((q) => q.p))}" fill="none" stroke="${haloCol}" stroke-opacity="${lit ? 0.75 : 0.30}" stroke-width="${lit ? 24 : 14}" stroke-linecap="round"/>`);
  push(`</g>`);
  for (const a of arms) {
    for (let i = 0; i < a.length - 1; i++) {
      const t = a[i].t / Math.PI;
      const wpx = 0.60 * widthAt(v.Zc + S.wz - v.s * Math.cos(a[i].t));
      let col = fillCol;
      if (!lit && stage === 'build') {
        // build-up: the head third runs from primary to accent (brighter) — position + brightness
        const head = fr - t;
        if (head < 0.16) col = ACCENT;
      }
      if (tear && Math.sign(tear.side) === a.sgn) col = mix(col, CAUTION, Math.min(1, emberAt(a[i].t) * 1.1));
      push(`<line x1="${f2(a[i].p[0])}" y1="${f2(a[i].p[1])}" x2="${f2(a[i + 1].p[0])}" y2="${f2(a[i + 1].p[1])}" stroke="${col}" stroke-width="${wpx.toFixed(1)}" stroke-linecap="round"/>`);
    }
  }
  for (const a of arms) {
    // white-hot core line on the lit fill
    push(`<polyline points="${pts(a.map((q) => q.p))}" fill="none" stroke="#FFFFFF" stroke-opacity="${lit ? 0.72 : 0.6}" stroke-width="2.6" stroke-linecap="round"/>`);
  }
  // head beads (meniscus) at the fill tips, rest and build-up only
  if (!lit && fr > 0.02) {
    for (const sgn of [1, -1]) {
      const th = sgn * fr * Math.PI;
      if (tearGap(th)) continue;
      const p = ringPt(th);
      const r = stage === 'build' ? 9 : 7;
      push(`<circle cx="${f2(p[0])}" cy="${f2(p[1])}" r="${r * 2.2}" fill="${stage === 'build' ? ACCENT : PRIMARY}" opacity="0.35" filter="url(#g6)"/>`);
      push(`<circle cx="${f2(p[0])}" cy="${f2(p[1])}" r="${(r * 1.45).toFixed(1)}" fill="url(#beadP)"/>`);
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
      // every tail points into the hole: the far lip's fall in, the near lip's reach over it
      const q = [], len = 24 * (0.72 + 0.62 * ((k * 0.618) % 1)), drop = len * (0.62 - 0.55 * c.dz), side = len * 0.35 * Math.sin(k * 2.4);
      for (let i = 0; i <= 6; i++) { const t = i / 6, X = c.X + c.dx * len * t - c.dz * side * t * t, Z = c.Z + c.dz * len * t + c.dx * side * t * t; q.push(P(X, height(S, v, c.X, c.Z) - drop * t * t, Z)); }
      push(`<polyline points="${pts(q)}" fill="none" stroke="${CAUTION}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>`);
      push(`<polyline points="${pts(q.slice(3))}" fill="none" stroke="#FFF3D6" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>`);
      push(`<circle cx="${f2(q[6][0])}" cy="${f2(q[6][1])}" r="7" fill="${CAUTION}" fill-opacity="0.5" filter="url(#g3)"/>`);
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
  if (st.mph > 11) {
    const b = (st.beta * Math.PI) / 180;
    const L = 120;
    const tip = [Math.sin(b) * L, v.Zc + Math.cos(b) * L];
    const tipP = P(tip[0], height(S, v, tip[0], tip[1]), tip[1]);
    const base = [Math.sin(b) * 52, v.Zc + Math.cos(b) * 52];
    const baseP = P(base[0], height(S, v, base[0], base[1]), base[1]);
    const col = Math.abs(st.beta) > 6 ? CAUTION : INK;
    push(`<line x1="${f2(baseP[0])}" y1="${f2(baseP[1])}" x2="${f2(tipP[0])}" y2="${f2(tipP[1])}" stroke="${col}" stroke-opacity="0.7" stroke-width="3" stroke-linecap="round"/>`);
    const side = [Math.cos(b) * 14, -Math.sin(b) * 14];
    const l1 = [tip[0] - Math.sin(b) * 22 + side[0], tip[1] - Math.cos(b) * 22 + side[1]];
    const l2 = [tip[0] - Math.sin(b) * 22 - side[0], tip[1] - Math.cos(b) * 22 - side[1]];
    const p1 = P(l1[0], height(S, v, l1[0], l1[1]), l1[1]);
    const p2 = P(l2[0], height(S, v, l2[0], l2[1]), l2[1]);
    push(`<polyline points="${pts([p1, tipP, p2])}" fill="none" stroke="${col}" stroke-opacity="0.7" stroke-width="3" stroke-linejoin="round" stroke-linecap="round"/>`);
  }

  // ----- the ball: polished steel bearing on the slope -----
  const R = v.ball;
  const bc = [contact[0], contact[1] - R * 0.92];
  push(`<ellipse cx="${f2(contact[0])}" cy="${f2(contact[1] + 2)}" rx="${R * 1.25}" ry="${R * 0.34}" fill="url(#ballShadow)"/>`);
  push(`<circle cx="${f2(bc[0])}" cy="${f2(bc[1])}" r="${R}" fill="url(#ballBody)"/>`);
  push(`<clipPath id="ballClip"><circle cx="${f2(bc[0])}" cy="${f2(bc[1])}" r="${R - 0.5}"/></clipPath>`);
  push(`<g clip-path="url(#ballClip)">`);
  push(`<ellipse cx="${f2(bc[0])}" cy="${f2(bc[1] - R * 0.35)}" rx="${R * 0.95}" ry="${R * 0.62}" fill="url(#ballSky)"/>`);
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
  const sx0 = 1920 - (cells * adv) / 2 - 34;
  for (let i = 0; i < cells; i++) {
    const cx = sx0 + adv * (i + 0.5);
    const d = digits.padStart(cells, ' ')[i];
    if (d !== ' ') push(`<text x="${f2(cx)}" y="${v.speedY}" text-anchor="middle" font-family="Saira" font-weight="${v.compact ? 500 : 300}" font-size="${f2(spSize)}" fill="${INK}" stroke="#000" stroke-opacity="${opt.daylight ? 0.9 : 0}" stroke-width="${opt.daylight ? 5 : 0}" paint-order="stroke">${d}</text>`);
  }
  push(`<text x="${f2(sx0 + cells * adv + 14)}" y="${v.speedY}" font-family="Saira Condensed" font-weight="700" font-size="${f2((v.compact ? 50 : 36) / 0.7)}" letter-spacing="3" fill="${GREY}" stroke="#000" stroke-opacity="${opt.daylight ? 0.9 : 0}" stroke-width="${opt.daylight ? 4 : 0}" paint-order="stroke">MPH</text>`);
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
  if (!v.compact) push(metric(1920 + dx, 'start', 'LAP', st.lap));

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
