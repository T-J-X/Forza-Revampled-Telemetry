// The clay wind-tunnel model as a height field, plan view, 240 px long, nose at y = -120 (scratch generator;
// the same functions move to tools/asset-forge/src/recipes/aero_smoke_tunnel.rs).
// 1 px = 19.05 mm (4.573 m over 240 px): the proportions of a rear-engined sports coupe.
// Clay, glass and tool marks after Porsche AG's photo DSC_7016 (a 911 clay on the mill, Style Porsche, 2024).
export const L = 240;
export function spline(P) { // monotone cubic (Fritsch-Carlson)
  const n = P.length, x = P.map((p) => p[0]), y = P.map((p) => p[1]), d = [], m = [];
  for (let i = 0; i < n - 1; i++) d.push((y[i + 1] - y[i]) / (x[i + 1] - x[i]));
  m.push(d[0]); for (let i = 1; i < n - 1; i++) m.push(d[i - 1] * d[i] <= 0 ? 0 : 2 / (1 / d[i - 1] + 1 / d[i])); m.push(d[n - 2]);
  return (t) => {
    if (t <= x[0]) return y[0]; if (t >= x[n - 1]) return y[n - 1];
    let i = 0; while (t > x[i + 1]) i++;
    const h = x[i + 1] - x[i], s = (t - x[i]) / h, s2 = s * s, s3 = s2 * s;
    return y[i] * (2 * s3 - 3 * s2 + 1) + h * m[i] * (s3 - 2 * s2 + s) + y[i + 1] * (3 * s2 - 2 * s3) + h * m[i + 1] * (s3 - s2);
  };
}
export const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v));
export const ss = (a, b, v) => { const t = clamp((v - a) / (b - a)); return t * t * (3 - 2 * t); };
export const smax = (a, b, k) => { const h = Math.max(0, k - Math.abs(a - b)) / k; return Math.max(a, b) + h * h * k * 0.25; };
export const smin = (a, b, k) => -smax(-a, -b, k);
const bump = (y, a, b, c, d) => ss(a, b, y) * (1 - ss(c, d, y));
// silhouette half width (body only, without mirrors)
const W0 = spline([[-117.5, 23], [-113, 31.5], [-106, 38], [-96, 42.4], [-84, 44.8], [-70, 45.8], [-54, 45.2], [-36, 43.6], [-14, 43.0], [8, 43.8], [28, 45.8], [46, 47.6], [62, 48.0], [78, 47.2], [92, 44.8], [103, 40.6], [111, 34.6], [116.5, 26]]);
export function halfW(y) {
  if (y <= -120 || y >= 120) return 0;
  if (y < -117.5) return 23 * Math.sqrt(Math.max(0, 1 - ((-117.5 - y) / 2.5) ** 2));
  if (y > 116.5) return 26 * Math.sqrt(Math.max(0, 1 - ((y - 116.5) / 3.5) ** 2));
  return W0(y);
}
const OUT = []; for (let i = 0; i <= 700; i++) { const t = i / 700, y = -120 * Math.cos(Math.PI * t); OUT.push([halfW(y), y]); }
export function inner(x, y) { // distance from (|x|, y) to the outline
  const ax = Math.abs(x); let b = 1e9;
  const c = Math.acos(clamp(-y / 120, -1, 1)) / Math.PI * 700, i0 = Math.max(0, Math.floor(c - 110)), i1 = Math.min(700, Math.ceil(c + 110));
  for (let i = i0; i <= i1; i++) { const p = OUT[i], d = (p[0] - ax) ** 2 + (p[1] - y) ** 2; if (d < b) b = d; }
  return Math.sqrt(b);
}
const HB = spline([[-120, 24], [-112, 29], [-100, 33], [-80, 37.6], [-60, 41.2], [-42, 44.2], [-20, 46.4], [10, 47.4], [40, 47.6], [62, 47], [80, 45], [96, 42], [106, 40], [120, 36]]); // centre-line height of the lower body
const RO = spline([[-120, 22], [-100, 17], [-80, 12], [-40, 9.5], [40, 9], [80, 10], [120, 11]]); // roll from the top down to the side
const G = spline([[-46, 34.5], [-30, 36.2], [-10, 36.6], [14, 36.2], [36, 34.2], [58, 30], [80, 24], [96, 19]]); // belt half width
const HR = spline([[-46, 47], [-20, 60], [-8, 64.6], [8, 66.4], [24, 65.4], [44, 61], [64, 54.6], [84, 47.2], [100, 42]]); // roof line
export function parts(x, y) {
  const ax = Math.abs(x), yF = -47 + 0.0125 * ax * ax, yR = 88 - 0.010 * ax * ax;
  return { f1: (y - yF) / 33, f2: (yR - y) / 50, f3: (G(y) - ax) / 13 };
}
export function height(x, y, dIn = null) {
  const ax = Math.abs(x), w = halfW(y); if (w <= 0) return 0;
  const d = dIn ?? inner(x, y);
  let z = HB(y) - 2.6 * (ax / 44) ** 2;
  const xf = 33.5 + 2.5 * ss(-110, -60, y);
  z += (6.6 * Math.exp(-(((ax - xf) / 9.2) ** 2))) * bump(y, -121, -96, -66, -30);       // front wings
  z -= 1.7 * Math.exp(-(((ax - 20) / 7) ** 2)) * bump(y, -108, -84, -60, -44);            // hood valleys
  z += 5.8 * Math.exp(-(((ax - 38.5) / 8.4) ** 2)) * bump(y, 14, 52, 78, 112);            // haunches
  z -= 1.8 * Math.exp(-(((ax - 41.5) / 5) ** 2)) * bump(y, -40, -18, 8, 30);              // door scallop
  const { f1, f2, f3 } = parts(x, y), t = smin(smin(f1, f2, 0.30), f3, 0.26);             // greenhouse
  if (t > -0.3) {
    const base = HB(y) - 1.0, top = HR(y) - 2.2 * (ax / 26) ** 2;
    z = smax(z, t <= 0 ? base + 16 * t : base + Math.max(0, top - base) * Math.sin(Math.min(t, 1) * Math.PI / 2) ** 0.92, 2.2);
  }
  z += 2.6 * ss(94, 108, y) * (1 - ss(111, 115, y)) * (1 - ss(29, 38, ax));                // tail lip under the wing
  const R = RO(y), q = clamp(1 - d / R), roll = (1 - q ** 2.5) ** (1 / 2.5);               // down to the floor at the outline
  z *= 0.28 + 0.72 * roll; if (d < 1.2) z *= clamp(d / 1.2) ** 0.35;
  return z;
}
const LINES = [
  [[0, -102.5], [12, -102], [21, -100], [26, -95.5], [28.6, -82], [30.6, -64], [32.6, -46]],                // front lid
  [[26, -95.5], [33, -99.5], [39.5, -98]],                                                                  // bumper seam
  [[33.5, -27], [36.5, -24], [39.5, -17], [43.2, -13]], [[34.5, 27], [38.5, 30.5], [42, 32.5], [46, 32.5]], // door
  [[20.5, 74], [22.5, 84], [23.5, 95], [22, 101], [0, 102.4]],                                              // engine lid
];
export function lineDist(ax, y) {
  let b = 99;
  for (const P of LINES) for (let i = 0; i < P.length - 1; i++) {
    const [x0, y0] = P[i], ex = P[i + 1][0] - x0, ey = P[i + 1][1] - y0, t = clamp(((ax - x0) * ex + (y - y0) * ey) / (ex * ex + ey * ey));
    b = Math.min(b, Math.hypot(ax - x0 - ex * t, y - y0 - ey * t));
  }
  return b;
}
export const lamp = (ax, y) => { const c = Math.cos(0.32), s = Math.sin(0.32), dx = ax - 34.6, dy = y + 86.5; return (1 - Math.hypot((dx * c + dy * s) / 6.4, (-dx * s + dy * c) / 10.2)) * 7.2; }; // px, > 0 in the lens
const hash = (n) => { const s = Math.sin(n * 127.1) * 43758.5453; return s - Math.floor(s); };
export const vnoise = (x, y) => { const i = Math.floor(x), j = Math.floor(y), f = x - i, g = y - j, u = f * f * (3 - 2 * f), v = g * g * (3 - 2 * g), h = (a, b) => hash(a + b * 57.3); return (h(i, j) * (1 - u) + h(i + 1, j) * u) * (1 - v) + (h(i, j + 1) * (1 - u) + h(i + 1, j + 1) * u) * v; };
export function detail(x, y) { // px added to the clay's height: shut lines, grille slats, lamp rims, tool marks
  const ax = Math.abs(x), l = lineDist(ax, y); let z = -0.85 * Math.exp(-((l / 0.5) ** 2));
  if (ax < 17.5 && y > 78 && y < 97) z -= 1.5 * ss(17.5, 16.6, ax) * ss(78, 78.8, y) * ss(97, 96.2, y) * ss(-0.15, 0.35, Math.sin((y - 78) * 2 * Math.PI / 3.8));
  z += 0.5 * Math.exp(-(((lamp(ax, y) + 0.8) / 0.7) ** 2));
  z += 0.055 * (0.35 + 0.65 * vnoise(x * 0.09 + 40, y * 0.02 + 40)) * Math.sin(2 * Math.PI * (x + 1.6 * vnoise(x * 0.05 + 90, y * 0.018 + 40)) / 3.1); // ball-mill passes
  return z;
}
export function glass(x, y) { // > 0 (px) on the film-black glass
  const ax = Math.abs(x), { f1, f2, f3 } = parts(x, y), px1 = 33, px2 = 50, px3 = 13;
  const ws = smin(smin((f1 - 0.07) * px1, (0.93 - f1) * px1, 3), (f3 - f1 - 0.20) * 11, 5);                                     // windscreen
  const sd = Math.min(smin(smin((f3 - 0.10) * px3, (0.80 - f3) * px3, 2), smin((f1 - f3 - 0.10) * 24, Math.min((f2 - f3 - 0.02) * 26, 41 - y), 6), 3), Math.abs(y - 7) - 1.1); // side glass, B-pillar
  const rw = smin(smin((f2 - 0.34) * px2, (0.90 - f2) * px2, 3), smin((f3 - f2 * 0.62 - 0.26) * 14, 20.5 - ax, 4), 5);            // rear window
  return Math.max(ws, sd, rw, lamp(ax, y));
}
// the wing: a plank on two swan necks; the mirrors on their stalks
export const WING = { x: 41.5, y0: 103, y1: 116.5, z: 59 };
export const wingField = (x, y) => { const qx = Math.abs(x) - WING.x + 2.2, qy = Math.abs(y - (WING.y0 + WING.y1) / 2) - (WING.y1 - WING.y0) / 2 + 2.2; return -(Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) + Math.min(Math.max(qx, qy), 0) - 2.2); };
export const wingZ = (x, y) => { const t = (y - WING.y0) / (WING.y1 - WING.y0); return WING.z + 2.0 * Math.sin(Math.PI * clamp(t * 0.9 + 0.1)) + 3.2 * t * t + (Math.abs(x) > WING.x - 1.9 ? 2.6 : 0); };
const mir = (ax, y) => 1 - Math.hypot((ax - 48.6) / 6.2, (y + 28 + (ax - 48) * 0.35) / 3.5);
export const mirrorField = (x, y) => { const ax = Math.abs(x), arm = Math.min(1.25 - Math.abs(y + 27.4 + (ax - 40) * 0.05), ax - 36, 46 - ax); return Math.max(mir(ax, y) * 4.2, arm); };
export const mirrorZ = (x, y) => { const e = mir(Math.abs(x), y); return e > 0 ? 41 + 6 * Math.sqrt(Math.min(1, e * 1.6)) : 40.5; };

if (process.argv[1]?.endsWith('car.mjs')) {
  const { savePng } = await import('./png.mjs');
  const Z = +(process.argv[3] || 3), PW = Math.round(128 * Z), PH = Math.round(256 * Z), out = new Float32Array(PW * PH * 3);
  const N = PW * PH, hz = new Float32Array(N), m = new Float32Array(N).fill(-99);
  for (let j = 0; j < PH; j++) for (let i = 0; i < PW; i++) {
    const x = (i + 0.5) / Z - 64, y = (j + 0.5) / Z - 128, k = j * PW + i;
    if (Math.abs(y) < 120 && Math.abs(x) < halfW(y)) { m[k] = glass(x, y); hz[k] = height(x, y) + (m[k] > 0 ? -0.35 : detail(x, y)); }
    if (mirrorField(x, y) > 0) { hz[k] = Math.max(hz[k], mirrorZ(x, y)); m[k] = -1; }
    if (wingField(x, y) > 0) { hz[k] = wingZ(x, y); m[k] = -1; }
  }
  const az = (+(process.argv[4] || -135)) * Math.PI / 180, el = 38 * Math.PI / 180, Lk = [Math.cos(az) * Math.cos(el), Math.sin(az) * Math.cos(el), Math.sin(el)];
  for (let j = 2; j < PH - 2; j++) for (let i = 2; i < PW - 2; i++) {
    const k = j * PW + i, gx = (hz[k + 1] - hz[k - 1]) * Z / 2, gy = (hz[k + PW] - hz[k - PW]) * Z / 2, nl = Math.hypot(gx, gy, 1), n = [-gx / nl, -gy / nl, 1 / nl];
    let sh = 1; for (let s = 2; s < 60 * Z; s += 2.3) { const q = Math.round(i + Lk[0] / Math.cos(el) * s), r = Math.round(j + Lk[1] / Math.cos(el) * s); if (q < 0 || r < 0 || q >= PW || r >= PH) break; if (hz[r * PW + q] > hz[k] + Math.tan(el) * s / Z + 0.15) { sh -= 0.35; if (sh <= 0) { sh = 0; break; } } }
    let ao = 0; for (let a = 0; a < 8; a++) { const ca = Math.cos(a * Math.PI / 4), sa = Math.sin(a * Math.PI / 4); let hm = 0; for (let s = 2; s < 24 * Z; s *= 1.7) { const q = Math.round(i + ca * s), r = Math.round(j + sa * s); if (q < 0 || r < 0 || q >= PW || r >= PH) break; hm = Math.max(hm, (hz[r * PW + q] - hz[k]) / (s / Z)); } ao += (1 - hm / Math.hypot(1, hm)) / 8; }
    const kd = Math.max(0, n[0] * Lk[0] + n[1] * Lk[1] + n[2] * Lk[2]) * sh, hl = Math.hypot(Lk[0], Lk[1], Lk[2] + 1), sp = Math.max(0, (n[0] * Lk[0] + n[1] * Lk[1] + n[2] * (Lk[2] + 1)) / hl);
    let c; if (m[k] <= -99) { const f = 0.004 + 0.02 * sh; c = [f, f, f * 1.05]; } else if (m[k] > 0) { const s = 0.004 + 0.10 * sp ** 60 * sh + 0.02 * n[2] * ao; c = [s, s * 1.03, s * 1.08]; } else { const e = 0.62 * kd + 0.20 * ao * (0.35 + 0.65 * n[2]) + 0.05 * sp ** 18 * sh; c = [0.46 * e, 0.25 * e, 0.14 * e]; }
    out[k * 3] = c[0]; out[k * 3 + 1] = c[1]; out[k * 3 + 2] = c[2];
  }
  savePng(process.argv[2], PW, PH, out);
}
