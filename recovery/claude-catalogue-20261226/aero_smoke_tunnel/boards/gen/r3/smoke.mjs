// AeroSmokeTunnel board r3: the smoke as eleven threads from the rake's nozzle tips (scratch generator).
//   beta = 0: every thread is an exact streamline of the Joukowski flow round the ellipse A = 120, B = 48 (RESEARCH.md §4,
//             scaled so that the ellipse is the 240 px car).
//   beta != 0: the lee side separates. Point vortices leave the two ends of the car (discrete vortex method, circle-theorem
//             images, 0.5 u^2 dt of circulation per step, MODEL) and the threads are streaklines of that unsteady flow, so
//             they roll up behind the car as real smoke does.
// A thread is 3.4 px at the nozzle and up to 0.35; it widens to 10 to 14 px and thins as it goes, with uneven density.
// "threads": [csv, set] reads the parcels the dash's own flow.rs computed (its dump_threads test) instead of computing them here.
// usage: node smoke.mjs <out.png> '<json>'  (alpha PNG: light in rgb, straight alpha 1, for screen compositing)
import { savePng } from './png.mjs';
const { NOZ, TIP, CAR, CS, dHole, WB, ss, clamp, SMOKE = { x0: -440, y0: -201, w: 880, h: 420 }, THREAD = { w0: 1, w1: 1 } } = await import(process.env.GEO ? `./geo_${process.env.GEO}.mjs` : './geo.mjs');
import { halfW, vnoise } from './car.mjs';
import { readFileSync } from 'node:fs';
const S = JSON.parse(process.argv[3] || '{}');
const A = 120 * CS, B = 48 * CS, a = (A + B) / 2, c2 = a * (A - B) / 2, U = 1;                 // a = 84, c^2 = 3024
const al = (S.alphaDeg || 0) * Math.PI / 180, Om = S.Omega || 0, sep = !!S.wake;
const ce = Math.cos(al), se = Math.sin(al);
// zeta -> z (outside the circle); body frame xi = screen y, eta = screen x
function inv(X, Y) { let re = X * X - Y * Y - 4 * c2, im = 2 * X * Y; const r = Math.hypot(re, im); let sr = Math.sqrt(Math.max(0, (r + re) / 2)), si = Math.sqrt(Math.max(0, (r - re) / 2)); if (im < 0) si = -si; if (sr * X + si * Y < 0) { sr = -sr; si = -si; } return [(X + sr) / 2, (Y + si) / 2]; }
const V = []; // shed vortices {x, y (z-plane), g, d (core^2 in zeta px^2)}
// velocity in the body plane at zeta = (X, Y): u - iv = (dF/dz) / (dzeta/dz), minus the frame's rotation
function vel(X, Y, skip = null) {
  let [x, y] = inv(X, Y); const r2 = x * x + y * y, r4 = r2 * r2;
  // U (e^{-ia} - a^2 e^{ia} / z^2)
  const zx = (x * x - y * y) / r4, zy = -2 * x * y / r4; // 1/z^2
  let wr = U * (ce - a * a * (ce * zx - se * zy)), wi = U * (-se - a * a * (ce * zy + se * zx));
  if (Om) { // dF_rot/dz = 2 i Om c2 a^2 / z^3
    const ix = x / r2, iy = -y / r2, z3x = zx * ix - zy * iy, z3y = zx * iy + zy * ix, k = 2 * Om * c2 * a * a; wr += -k * z3y; wi += k * z3x;
  }
  const j2x = 1 - c2 * zx, j2y = -c2 * zy, J2 = j2x * j2x + j2y * j2y; // dzeta/dz
  for (const v of V) { // -i g / 2pi [1/(z - zv) - 1/(z - a^2/conj zv)] with a soft core
    const k = v.g / (2 * Math.PI), e = v.d / Math.max(0.15, J2);
    if (v !== skip) { const dx = x - v.x, dy = y - v.y, q = dx * dx + dy * dy + e; wr += -k * dy / q; wi += -k * dx / q; }
    const m = a * a / (v.x * v.x + v.y * v.y), ex = x - v.x * m, ey = y - v.y * m, p = ex * ex + ey * ey + e; wr += k * ey / p; wi += k * ex / p;
  }
  const u = (wr * j2x + wi * j2y) / Math.max(J2, 0.02), w = -(wi * j2x - wr * j2y) / Math.max(J2, 0.02);
  return [u + Om * Y, w - Om * X]; // psi_rel = Im F + Om |zeta|^2 / 2
}
const surf = (th, f = 1) => { const x = a * f * Math.cos(th), y = a * f * Math.sin(th), r2 = x * x + y * y; return [x * (1 + c2 / r2), y * (1 - c2 / r2)]; };
const dt = 5, STEPS = S.steps || 260, parcels = Array.from({ length: NOZ.length + 3 }, () => []);
const THREADS = NOZ.flatMap((x) => (x === CAR[0] && !sep ? [[TIP - CAR[1], -0.7, 0.5], [TIP - CAR[1], 0.7, 0.5]] : [[TIP - CAR[1], x - CAR[0], 1]]));
const TH = [S.thNose ?? (Math.PI - Math.sign(al) * 0.55), S.thTail ?? (Math.sign(al) * 0.10)];
if (sep) for (const th of TH) { const p = surf(th, S.lift ?? 1.06); THREADS.push([p[0], p[1], S.skin ?? 0.75]); }
const clampOut = (P) => { let [x, y] = inv(P[0], P[1]); const r = Math.hypot(x, y); if (r < a * 1.012) { x *= a * 1.012 / r; y *= a * 1.012 / r; const r2 = x * x + y * y; P[0] = x * (1 + c2 / r2); P[1] = y * (1 - c2 / r2); } };
const step2 = (P, skip) => { const v1 = vel(P[0], P[1], skip), mx = P[0] + 0.5 * dt * v1[0], my = P[1] + 0.5 * dt * v1[1], v2 = vel(mx, my, skip); P[0] += dt * v2[0]; P[1] += dt * v2[1]; clampOut(P); };
const thN = Math.PI + (al > 0 ? 0.10 : -0.10) * 1, thT = 0; // separation at the nose's lee edge and at the tail
if (S.threads) { // set,thread,x,y,path,born
  const rows = readFileSync(S.threads[0], 'utf8').split('\n').map((l) => l.trim().split(',')).filter((r) => r[0] === S.threads[1]), count = Math.max(...rows.map((r) => +r[1])) + 1;
  THREADS.length = 0; parcels.length = 0;
  for (let k = 0; k < count; k++) { const P = rows.filter((r) => +r[1] === k).map((r) => ({ P: [+r[2], +r[3]], s: +r[4], n: +r[5] / dt })); parcels.push(P); const skin = k >= count - 2, half = !skin && P.length && Math.abs(P[0].P[1]) < 1.5; THREADS.push([0, 0, skin ? (sep ? (S.skin ?? 0.75) : 0) : half ? 0.5 : 1]); }
}
for (let n = 0; n < (S.threads ? 0 : STEPS); n++) {
  if (sep) {
    for (const [th, off] of TH.map((t) => [t, S.lift ?? 1.06])) {
      const p = surf(th, 1.02), v = vel(p[0], p[1]), sp = Math.min(2.6, Math.hypot(v[0], v[1])), q = surf(th, off), t = [-Math.sin(th), Math.cos(th)];
      const dirv = Math.sign(v[0] * (-A * Math.sin(th)) + v[1] * (B * Math.cos(th))) || 1; // which way the surface flow runs
      const g = dirv * 0.5 * sp * sp * dt * (S.shed ?? 0.62) * Math.min(1, n / 30), z = inv(q[0], q[1]); V.push({ x: z[0], y: z[1], g, d: (S.core ?? 22) * CS * CS, n });
    }
    const Q = V.map((v) => { const r2 = v.x * v.x + v.y * v.y, P = [v.x * (1 + c2 / r2), v.y * (1 - c2 / r2)]; step2(P, v); return P; });
    V.forEach((v, i) => { const z = inv(Q[i][0], Q[i][1]); v.x = z[0]; v.y = z[1]; v.d += (S.visc ?? 0.25) * dt; });
    while (V.length > (S.maxV || 150)) V.shift();
  }
  for (let k = 0; k < THREADS.length; k++) {
    for (const p of parcels[k]) { const o0 = p.P[0], o1 = p.P[1]; step2(p.P, null); p.s += Math.hypot(p.P[0] - o0, p.P[1] - o1); p.age++; }
    { const Q = parcels[k]; for (let i = Q.length - 1; i > 0; i--) { const p = Q[i - 1], n2 = Q[i], L2 = Math.hypot(p.P[0] - n2.P[0], p.P[1] - n2.P[1]); if (L2 > 9 && L2 < 60 && Q.length < 700) Q.splice(i, 0, { P: [(p.P[0] + n2.P[0]) / 2, (p.P[1] + n2.P[1]) / 2], s: (p.s + n2.s) / 2, age: (p.age + n2.age) / 2, n: (p.n + n2.n) / 2 }); } }
    parcels[k].unshift({ P: [THREADS[k][0], THREADS[k][1]], s: 0, age: 0, n });
    parcels[k] = parcels[k].filter((p) => p.P[0] < WB - CAR[1] + 40 && Math.abs(p.P[1]) < 520 && p.P[0] > -260);
  }
}
if (S.debug) console.log('vortices', V.length, 'parcels', parcels.map((p) => p.length).join(','));
const show = (P) => { const [X, Y] = P, q = Math.abs(X) / A; if (q >= 1.02) return P; const we = B * Math.sqrt(Math.max(0, 1 - q * q)), wc = halfW(X / CS) * CS + 2.2 * Math.max(0, 1 - q ** 6), push = Math.max(0, wc - we); return [X, Y + Math.sign(Y || 1) * push * Math.exp(-Math.max(0, Math.abs(Y) - we) / 26)]; };
for (const Q of parcels) for (const p of Q) p.D = show(p.P);
// ---- draw: each thread is a sheaf of fine strands whose spread grows with the way it has gone ----
const Z = 2, W = SMOKE.w, H = SMOKE.h, X0 = SMOKE.x0, Y0 = SMOKE.y0, w2 = W * Z, h2 = H * Z, L = new Float32Array(w2 * h2);
const STR = 9, peak = S.peak ?? 0.35, fade = S.fade ?? 1;
for (let k = 0; k < THREADS.length; k++) {
  const P = parcels[k], tw = THREADS[k][2]; if (P.length < 3 || !tw) continue;
  const raw = P.slice(1).map((n, i) => clamp(dt * Math.max(0.05, P[i].n - n.n) / Math.max(0.5, Math.hypot(n.D[1] - P[i].D[1], n.D[0] - P[i].D[0])), 0.18, 1.25));
  const thin = raw.map((_, i) => { let s = 0, w = 0; for (let j = -3; j <= 3; j++) if (raw[i + j] !== undefined) { const g = 4 - Math.abs(j); s += raw[i + j] * g; w += g; } return s / w; }), full = P.length > 100 && Math.abs(P[P.length - 1].P[0]) < WB - CAR[1];
  for (let st = 0; st < STR; st++) {
    const q = (st - (STR - 1) / 2) / ((STR - 1) / 2), wgt = Math.exp(-1.6 * q * q) * (0.75 + 0.5 * vnoise(k * 7.3 + st * 3.1 + 50, 11.5));
    for (let i = 0; i < P.length - 1; i++) {
      const p = P[i], n = P[i + 1], dx = n.D[1] - p.D[1], dy = n.D[0] - p.D[0], len = Math.hypot(dx, dy); if (len < 1e-3 || len > 60) continue;
      const nx = -dy / len, ny = dx / len, steps = Math.max(1, Math.ceil(len * Z / 0.8));
      for (let j = 0; j < steps; j++) {
        const t = j / steps, s = p.s + (n.s - p.s) * t, em = (p.n + (n.n - p.n) * t) * dt * (S.sp ?? 1) + (S.phase || 0) * 300; // emission time: the density travels with the smoke
        const g = clamp(s / 330), tk = THREAD.w0 + (THREAD.w1 - THREAD.w0) * g, half = tk * (0.8 + 4.0 * g ** 0.9), sig = tk * (0.6 + 0.62 * g);          // 3.4 px at the tip, 10 to 14 px at the end
        const wob = (vnoise(em * 0.021 + k * 13 + st * 5.7 + 200, 3.3 + st) - 0.5) * 4.6 * g;
        const off = q * half + wob * 1.5, X = (p.D[1] + dx * t + nx * off + CAR[0] - X0) * Z, Y = (p.D[0] + dy * t + ny * off + CAR[1] - Y0) * Z;
        const dens = 0.62 + 0.76 * vnoise(em * 0.034 + k * 31 + 300, 7.1 + st * 0.35) * (0.45 + 0.55 * g) + 0.2 * (1 - g);
        const stretch = (thin[i] + ((thin[i + 1] ?? thin[i]) - thin[i]) * t) * (full ? clamp((P.length - 2 - i - t) / 12) : 1); // smoke that is drawn out thins, evenly along the thread
        const amp = tw * wgt * dens * stretch / (half + sig) * 0.8 / Z / Z;
        const r = Math.ceil(sig * Z * 2.6), ix = Math.round(X), iy = Math.round(Y), is = 1 / (2 * (sig * Z) ** 2);
        for (let yy = iy - r; yy <= iy + r; yy++) { if (yy < 0 || yy >= h2) continue; for (let xx = ix - r; xx <= ix + r; xx++) { if (xx < 0 || xx >= w2) continue; L[yy * w2 + xx] += amp * Math.exp(-((xx - X) ** 2 + (yy - Y) ** 2) * is); } }
      }
    }
  }
}
// ---- resolve: normalise at the nozzle, soft knee to the cap, mask to the window and round the car ----
let gain = S.gain ?? 0.25; { const ref = []; for (let k = 0; k < NOZ.length; k++) { const xc = Math.round((NOZ[k] - X0) * Z), yc = Math.round((TIP + 6 - Y0) * Z); let m = 0; for (let d = -14; d <= 14; d++) m = Math.max(m, L[yc * w2 + xc + d]); ref.push(m); } ref.sort((x, y) => x - y); if (S.debug) console.log('gain that puts the median tip at the peak', (peak / ref[ref.length >> 1]).toFixed(4)); }
const lin = new Float32Array(W * H * 3); let mx = 0;
for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
  let v = 0; for (let j = 0; j < Z; j++) for (let i = 0; i < Z; i++) v += L[(y * Z + j) * w2 + x * Z + i]; v = v / (Z * Z) * gain;
  const lx = X0 + x + 0.5, ly = Y0 + y + 0.5, cap = peak, kn = 0.62 * cap; if (v > kn) v = kn + (cap - kn) * (1 - Math.exp(-(v - kn) / (cap - kn)));
  const cyl = ly - CAR[1], cxl = lx - CAR[0]; const inCar = Math.abs(cyl) < 120.5 * CS ? Math.abs(cxl) - halfW(cyl / CS) * CS : 9;
  v *= fade * ss(0, 14, dHole(lx, ly)) * ss(-0.4, 1.4, inCar) * (1 - 0.6 * ss(WB - 46, WB - 8, ly));
  const i = (y * W + x) * 3; lin[i] = v * 0.93; lin[i + 1] = v * 1.0; lin[i + 2] = v * 1.13; if (v > mx) mx = v;
}
savePng(process.argv[2], W, H, lin, null, true);
console.log(process.argv[2].split(/[\\/]/).pop(), 'peak', mx.toFixed(3), 'vortices', V.length);
