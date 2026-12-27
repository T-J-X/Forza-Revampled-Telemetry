// AeroSmokeTunnel lit-smoke plate for board r2 (scratch tool, not a repo file).
// Every pixel comes from the exact stream function in flow.mjs: the smoke ribbons are psi = psi_k
// contours seeded at the 11 rake nozzles, width from 1/|u| (Van Dyke Fig. 1, B4), diffusing and
// thinning downstream, lit from one side; timelines (the drifting dashes) from the RK2 travel time
// along each line with the drift cap D <= 120 px; a light-sheet haze striated by psi; and, when
// braking, the stagnation fan |u|/U < 0.3 in amber at <= 30%.
// Usage: node plate.mjs <out.png> <state json>
import { writeFileSync } from 'node:fs';
import { deflateSync } from 'node:zlib';
import { makeFlow } from './flow.mjs';

const W = 980, H = 430, CX = 490, CY = 215;    // window 1:1 at 4K; car centre
const S = JSON.parse(process.argv[3] || '{}');
const flow = makeFlow({ alpha: (S.alphaDeg || 0) * Math.PI / 180, Omega: S.Omega || 0, foppl: S.foppl || 0 });
const U = 1;
const NOZ = 11, PITCH = 52, RAKE_Y = 4;
const xiOf = (Y) => Y - CY, etaOf = (X) => X - CX;

// ---- rake lines: psi values at the nozzles, and RK2 marches for travel time ----
const nozX = Array.from({ length: NOZ }, (_, k) => CX + (k - 5) * PITCH);
const psiK = nozX.map((X) => flow.psi(xiOf(RAKE_Y), etaOf(X)));
const GRID = 4, GW = Math.ceil(W / GRID), GH = Math.ceil(H / GRID);
const tgrid = Array.from({ length: NOZ }, () => new Map());
function march(k, dX) {
  let X = nozX[k] + dX, Y = RAKE_Y, t = 0, s = 0;
  for (let i = 0; i < 4000; i++) {
    const key = Math.floor(Y / GRID) * GW + Math.floor(X / GRID);
    const g = tgrid[k]; if (!g.has(key)) g.set(key, []); g.get(key).push([X, Y, t, s]);
    const v1 = flow.vel(xiOf(Y), etaOf(X)); // [u_xi, u_eta] -> screen (u_eta, u_xi)
    const sp1 = Math.hypot(v1[0], v1[1]); if (sp1 < 0.02) break;
    const h = 1.0 / sp1; // ~1 px per step
    const Xm = X + 0.5 * h * v1[1], Ym = Y + 0.5 * h * v1[0];
    const v2 = flow.vel(xiOf(Ym), etaOf(Xm)); const sp2 = Math.hypot(v2[0], v2[1]); if (sp2 < 0.02) break;
    const h2 = 1.0 / sp2;
    X += h2 * v2[1]; Y += h2 * v2[0]; t += h2; s += 1;
    if (X < -8 || X > W + 8 || Y < -8 || Y > H + 8) break;
  }
}
for (let k = 0; k < NOZ; k++) { march(k, 0); if (Math.abs(psiK[k]) < 1e-6 || k === 5) { march(k, -0.6); march(k, 0.6); } }
function travel(k, X, Y) {
  const gx = Math.floor(X / GRID), gy = Math.floor(Y / GRID); let best = null, bd = 1e9;
  for (let dy = -2; dy <= 2; dy++) for (let dx = -2; dx <= 2; dx++) {
    const arr = tgrid[k].get((gy + dy) * GW + gx + dx); if (!arr) continue;
    for (const p of arr) { const d = (p[0] - X) ** 2 + (p[1] - Y) ** 2; if (d < bd) { bd = d; best = p; } }
  }
  return best;
}

// ---- per-pixel field ----
const lam = 64, phase0 = S.phase || 0, fade = S.fade ?? 1, brake = S.brake || 0;
const LIGHT = [-Math.cos((S.lightDeg || 0) * Math.PI / 180), -0.35]; // light comes from the left (lateral G moves it)
const lin = new Float32Array(W * H * 3);
const smoke = [0.94, 1.0, 1.07], smokeLum = 0.2126 * 0.94 + 0.7152 + 0.0722 * 1.07;
const amber = [1.0, 0.62, 0.12], amberLum = 0.2126 + 0.7152 * 0.62 + 0.0722 * 0.12;
const sstep = (e0, e1, x) => { const t = Math.min(1, Math.max(0, (x - e0) / (e1 - e0))); return t * t * (3 - 2 * t); };
const dirA = [Math.cos(flow.alpha), Math.sin(flow.alpha)]; // free stream in (xi, eta)
let maxY = 0;
for (let Y = 0; Y < H; Y++) for (let X = 0; X < W; X++) {
  const xi = xiOf(Y + 0.5), eta = etaOf(X + 0.5);
  const i = (Y * W + X) * 3;
  const ein = (xi * xi) / (90 * 90) + (eta * eta) / (36 * 36);
  if (ein < 1) continue; // the body: the car is drawn over it
  const p = flow.psi(xi, eta), v = flow.vel(xi, eta), sp = Math.max(1e-4, Math.hypot(v[0], v[1]));
  // nearest rake line in px
  let k = 0, dmin = 1e9, ds = 0;
  for (let j = 0; j < NOZ; j++) { const d = Math.abs(p - psiK[j]) / sp; if (d < dmin) { dmin = d; k = j; ds = (p - psiK[j]) / sp; } }
  // downstream distance and the line's own travel time
  const tp = travel(k, X + 0.5, Y + 0.5);
  const sdown = tp ? tp[3] : Math.max(0, Y);
  const grow = 1 + sdown / 620;
  const wfac = Math.min(2.2, Math.max(0.65, U / sp));
  const sigma = 3.8 * wfac * grow;
  let core = (Math.exp(-(ds * ds) / (2 * sigma * sigma)) + 0.05 * Math.exp(-(ds * ds) / (2 * 9 * sigma * sigma))) / Math.sqrt(grow);
  // lit side: the half of the ribbon that faces the light gets a soft highlight
  const n = [v[0] / sp, -v[1] / sp]; // grad psi in screen (X,Y) = (u_xi, -u_eta)/|u|
  const facing = (n[0] * LIGHT[0] + n[1] * LIGHT[1]) * Math.sign(ds || 1);
  const lit = facing > 0 ? 0.22 * Math.exp(-((Math.abs(ds) - 0.55 * sigma) ** 2) / (2 * (0.45 * sigma) ** 2)) / Math.sqrt(grow) : 0;
  // timelines: a pulsed smoke wire; parcels lag by D = U t - s, capped at 120 px
  let tl = 0;
  if (tp) {
    const lag = Math.min(120, U * tp[2] - tp[3]);
    const pos = tp[3] + lag; // equivalent free-stream distance
    const f = ((pos / lam - phase0) % 1 + 1) % 1;
    tl = Math.exp(-(((f - 0.5) * lam) ** 2) / (2 * 7.5 * 7.5));
  }
  const ribbon = (core + lit) * (0.84 + 0.16 * tl);
  // light sheet haze: brighter at the rake, striated by psi at the speed spacing
  const sheet = 0.004 * (0.88 + 0.12 * Math.cos(2 * Math.PI * p / (S.dpsi || 20))) * (1 - 0.55 * sstep(0, H, Y)) * (0.75 + 0.25 * Math.exp(-(((X - CX) / 420) ** 2)));
  // edge dissolve inside the frame
  const edge = sstep(0, 26, X) * sstep(0, 26, W - X) * sstep(0, 10, Y) * sstep(0, 26, H - Y);
  let Ylum = Math.min(0.22, 0.22 * Math.min(1, ribbon) + sheet) * edge * fade;
  let rgb = [smoke[0] * Ylum / smokeLum, smoke[1] * Ylum / smokeLum, smoke[2] * Ylum / smokeLum];
  // stagnation fan, steady, <= 30% amber over the ink, upstream half only
  if (brake > 0) {
    const up = (xi * dirA[0] + eta * dirA[1]) < 0;
    const r = sp / U;
    if (up && r < 0.5) {
      const op = 0.30 * brake * (0.35 * sstep(0.5, 0.3, r) + 0.65 * sstep(0.3, 0.1, r)) * edge;
      const aY = 0.53 * op;
      rgb = rgb.map((c, j) => c * (1 - op) + amber[j] * aY / amberLum);
      Ylum = Ylum * (1 - op) + aY;
    }
  }
  lin[i] = rgb[0]; lin[i + 1] = rgb[1]; lin[i + 2] = rgb[2];
  if (Ylum > maxY) maxY = Ylum;
}

// ---- encode sRGB PNG ----
const enc = (x) => { x = Math.max(0, Math.min(1, x)); return Math.round(255 * (x <= 0.0031308 ? 12.92 * x : 1.055 * Math.pow(x, 1 / 2.4) - 0.055)); };
const raw = Buffer.alloc((W * 3 + 1) * H);
for (let Y = 0; Y < H; Y++) { raw[Y * (W * 3 + 1)] = 0; for (let X = 0; X < W * 3; X++) raw[Y * (W * 3 + 1) + 1 + X] = enc(lin[Y * W * 3 + X]); }
const crcT = new Int32Array(256).map((_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c; });
const crc = (b) => { let c = -1; for (const x of b) c = crcT[(c ^ x) & 255] ^ (c >>> 8); return (c ^ -1) >>> 0; };
const chunk = (t, d) => { const l = Buffer.alloc(4); l.writeUInt32BE(d.length); const td = Buffer.concat([Buffer.from(t), d]); const c = Buffer.alloc(4); c.writeUInt32BE(crc(td)); return Buffer.concat([l, td, c]); };
const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(W, 0); ihdr.writeUInt32BE(H, 4); ihdr[8] = 8; ihdr[9] = 2;
writeFileSync(process.argv[2], Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ihdr), chunk('IDAT', deflateSync(raw, { level: 9 })), chunk('IEND', Buffer.alloc(0))]));
console.log(process.argv[2], 'max luminance', maxY.toFixed(3), 'psi_k', psiK.map((x) => x.toFixed(1)).join(','));
