// HopfFibration board round 1 (orch-abstract, 2026-12-09). Scratch generator, not repo code.
// Maths: fibre over b = (sin a cos p, sin a sin p, cos a) on S2 is z1 = cos(a/2) e^{i(s+p)}, z2 = sin(a/2) e^{is},
// s in [0, 2pi); stereographic projection from S3 to R3: (x1, x2, x3) / (1 - x4). Every fibre is an exact circle.
// Layout: RESEARCH.md "Research-ahead check" -> "Layout that is not the shared skeleton".
import { writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const OUT = dirname(fileURLToPath(import.meta.url)); // round 2
const AX = 1920, AY = 1835, DEG = Math.PI / 180;
const SHIFT = '#FF5A1F';
const ELEV = 25 * DEG;
const NR = 16, NP = 96;
const RAMP = [[96, 200, 255], [150, 130, 255], [255, 120, 190]];
function hue(k) { const t = k / NR; const [a, b, u] = t < 0.5 ? [RAMP[0], RAMP[1], t * 2] : [RAMP[1], RAMP[2], (t - 0.5) * 2]; return a.map((v, i) => v + (b[i] - v) * u); }

function rotX(v, t) { const [x, y, z] = v; return [x, y * Math.cos(t) - z * Math.sin(t), y * Math.sin(t) + z * Math.cos(t)]; }
function rotY(v, t) { const [x, y, z] = v; return [x * Math.cos(t) + z * Math.sin(t), y, -x * Math.sin(t) + z * Math.cos(t)]; }

// Base points: circle at polar angle th, azimuths p_k (+ slide), tilted by the felt force.
function basePts(th, slide, glat, glong) {
  const pts = [];
  for (let k = 0; k < NR; k++) {
    const p = (2 * Math.PI * k) / NR + slide;
    let b = [Math.sin(th) * Math.cos(p), Math.sin(th) * Math.sin(p), Math.cos(th)];
    b = rotY(b, 25 * DEG * glat);       // lateral: toward the side the car is pushed
    b = rotX(b, -25 * DEG * glong);     // longitudinal: braking leans it forward
    pts.push(b);
  }
  return pts;
}
function fibre(b) {
  const a = Math.acos(Math.max(-1, Math.min(1, b[2]))), p = Math.atan2(b[1], b[0]);
  const out = [];
  for (let i = 0; i <= NP; i++) {
    const s = (2 * Math.PI * i) / NP;
    const x1 = Math.cos(a / 2) * Math.cos(s + p), x2 = Math.cos(a / 2) * Math.sin(s + p);
    const x3 = Math.sin(a / 2) * Math.cos(s), x4 = Math.sin(a / 2) * Math.sin(s);
    const d = 1 - x4;
    out.push([x1 / d, x2 / d, x3 / d]);
  }
  return out;
}
// Camera: the torus axis is x3 (up); seen from ELEV above its plane. Returns [sx, sy(up), depth].
function cam(v, par) {
  const [x1, x2, x3] = v;
  const depth = x2 * Math.cos(ELEV) - x3 * Math.sin(ELEV);
  return [x1 + par * depth, x2 * Math.sin(ELEV) + x3 * Math.cos(ELEV), depth];
}

function board(s) {
  const f = Math.max(0, Math.min(1, (s.rpm - s.idle) / (s.shiftRpm - s.idle)));
  const th = (40 + 70 * f) * DEG;
  // Zoom fits the figure as drawn, lean included (zoom policy option b, RESEARCH open question 1), in 640 x 280.
  let mx = 0, my = 0;
  for (const b of basePts(th, s.slide * 22.5 * DEG, s.glat, s.glong)) for (const v of fibre(b)) { const [sx, sy] = cam(v, 0); mx = Math.max(mx, Math.abs(sx)); my = Math.max(my, Math.abs(sy)); }
  const scale = Math.min(320 / mx, 126 / my); // fit 640 x 252: clears the tach numerals (round-1 finding)
  const CX = AX, CY = AY + 30;
  const par = 4 / 100 * Math.hypot(s.glat, s.glong); // parallax 4 px per g between near and far (tiny)
  const thr = 0.62 + 0.38 * s.thr;

  // Segments, far to near.
  const segs = [];
  basePts(th, s.slide * 22.5 * DEG, s.glat, s.glong).forEach((b, k) => {
    const pts = fibre(b).map((v) => cam(v, par));
    for (let i = 0; i < NP; i++) {
      const a = pts[i], c = pts[i + 1];
      const L = Math.hypot((a[0] - c[0]) * scale, (a[1] - c[1]) * scale);
      if (L > 200) continue; // guard near the far pole
      segs.push({ k, a, c, dz: (a[2] + c[2]) / 2 });
    }
  });
  segs.sort((u, v) => v.dz - u.dz);
  let dmin = Infinity, dmax = -Infinity; for (const g of segs) { dmin = Math.min(dmin, g.dz); dmax = Math.max(dmax, g.dz); }
  let rings = '';
  const P = (v) => `${(CX + v[0] * scale).toFixed(1)},${(CY - v[1] * scale).toFixed(1)}`;
  // Depth bands, far to near: each band draws its black edges, then its lights, so a ring never cuts
  // itself but a nearer ring still shows over a farther one at every crossing.
  const NB = 28; const bands = Array.from({ length: NB }, () => ({ e: '', l: '' }));
  for (const g of segs) {
    const near = 1 - (g.dz - dmin) / (dmax - dmin || 1); // 1 near, 0 far
    const bi = Math.min(NB - 1, Math.floor(near * NB));
    const w = 2.4 + 4.6 * near;
    const lum = (0.32 + 0.68 * near) * thr;
    const ang = Math.atan2((g.c[1] - g.a[1]), (g.c[0] - g.a[0])); const facing = 0.55 + 0.45 * Math.abs(Math.sin(ang - 2.36)); const col = hue(g.k).map((v) => Math.round(v * lum * facing)); const core = hue(g.k).map((v) => Math.round(Math.min(255, (v * 0.6 + 100) * lum * facing)));
    bands[bi].e += `<path d="M${P(g.a)}L${P(g.c)}" stroke="#000" stroke-width="${(w + 5).toFixed(1)}" stroke-linecap="butt"/>`;
    bands[bi].l += `<path d="M${P(g.a)}L${P(g.c)}" stroke="rgb(${col.join(',')})" stroke-width="${w.toFixed(1)}" stroke-linecap="round"/><path d="M${P(g.a)}L${P(g.c)}" stroke="rgb(${core.join(',')})" stroke-width="${(w * 0.28).toFixed(2)}" stroke-linecap="round" transform="translate(${(-w * 0.18).toFixed(2)},${(-w * 0.18).toFixed(2)})"/>`;
  }
  for (const b of bands) rings += b.e + b.l;

  // Instrument ellipse: tach on the lower half (t 180 -> 0 through 90), lit from the left.
  const ea = 540, eb = 200, ecx = AX, ecy = AY + 30;
  const ep = (t, off = 0) => { const x = ea * Math.cos(t * DEG), y = eb * Math.sin(t * DEG); const nx = Math.cos(t * DEG) / ea, ny = Math.sin(t * DEG) / eb, l = Math.hypot(nx, ny); return [ecx + x + off * nx / l, ecy + y + off * ny / l]; };
  const tachPath = (f0, f1) => { const q = []; for (let i = 0; i <= 120; i++) { const t = 180 - 180 * (f0 + (f1 - f0) * i / 120); const [x, y] = ep(t); q.push(x.toFixed(1) + ',' + y.toFixed(1)); } return 'M' + q.join('L'); };
  const tf = Math.min(1, s.rpm / s.maxRpm), atShift = s.rpm >= s.shiftRpm;
  let tach = `<path d="${tachPath(0, 1)}" fill="none" stroke="#1C1C20" stroke-width="8" stroke-linecap="round"/>`;
  tach += `<path d="${tachPath(0, Math.max(0.003, tf))}" fill="none" stroke="url(#tachLit)" stroke-width="8" stroke-linecap="round"/>`;
  { const t = 180 - 180 * (s.shiftRpm / s.maxRpm); const [x0, y0] = ep(t, -10), [x1, y1] = ep(t, 10); tach += `<line x1="${x0.toFixed(1)}" y1="${y0.toFixed(1)}" x2="${x1.toFixed(1)}" y2="${y1.toFixed(1)}" stroke="#B8441A" stroke-width="3"/>`; }
  for (let k = 0; k <= Math.floor(s.maxRpm / 1000); k++) {
    const t = 180 - 180 * (k * 1000 / s.maxRpm);
    const [x0, y0] = ep(t, -6), [x1, y1] = ep(t, -14);
    tach += `<line x1="${x0.toFixed(1)}" y1="${y0.toFixed(1)}" x2="${x1.toFixed(1)}" y2="${y1.toFixed(1)}" stroke="#767A82" stroke-width="2"/>`;
    if (t > 30 && t < 150) { const [nx, ny] = ep(t, -38); tach += `<text x="${nx.toFixed(1)}" y="${(ny + 12).toFixed(1)}" font-family="Barlow Semi Condensed" font-weight="500" font-size="34" fill="#767A82" text-anchor="middle">${k}</text>`; }
  }
  // Lamp brackets: upper ends of the ellipse, t 180 -> 225 (left) and 0 -> -45 (right), equal arc length.
  const lf = Math.max(0, Math.min(1, (s.rpm - s.shiftRpm * 0.8) / (s.shiftRpm * 0.2)));
  const stages = s.limiter ? 5 : Math.floor(lf * 5 + 1e-6);
  const stageCol = ['#7FD8FF', '#7FD8FF', '#FFC861', '#FF9A3D', SHIFT];
  const N = 2000, acc = [0]; let prev = ep(180);
  for (let i = 1; i <= N; i++) { const q = ep(180 + 45 * i / N); acc.push(acc[i - 1] + Math.hypot(q[0] - prev[0], q[1] - prev[1])); prev = q; }
  let lamps = '';
  for (let j = 0; j < 5; j++) {
    const target = acc[N] * j / 4; const i = acc.findIndex((v) => v >= target - 1e-6);
    const t = 180 + 45 * i / N;
    for (const side of [-1, 1]) {
      const [x, y] = ep(t);
      const lx = side < 0 ? x : 2 * AX - x;
      const lit = s.limiter ? s.strobeOn : j < stages;
      const col = s.limiter ? SHIFT : stageCol[j];
      if (lit) lamps += `<circle cx="${lx.toFixed(1)}" cy="${y.toFixed(1)}" r="20" fill="${col}" opacity="0.3" filter="url(#glow)"/><circle cx="${lx.toFixed(1)}" cy="${y.toFixed(1)}" r="14" fill="${col}"/>`;
      else lamps += `<circle cx="${lx.toFixed(1)}" cy="${y.toFixed(1)}" r="14" fill="url(#lampOff)" stroke="#2C2C32" stroke-width="1.2"/>`;
    }
  }

  // Base sphere inset at (-260, -205), R 85: the live circle on S2 and its 16 base points.
  const sx0 = AX - 260, sy0 = AY - 205, SR = 85;
  const sphProj = (b) => { const v = rotX(b, -70 * DEG); return [sx0 + v[0] * SR, sy0 - v[2] * SR, v[1]]; };
  let sphere = `<circle cx="${sx0}" cy="${sy0}" r="${SR}" fill="url(#sph)" stroke="#3A3A42" stroke-width="1.5"/>`;
  { const q = []; for (let i = 0; i <= 96; i++) { const p = 2 * Math.PI * i / 96; const [x, y] = sphProj([Math.cos(p), Math.sin(p), 0]); q.push(x.toFixed(1) + ',' + y.toFixed(1)); } sphere += `<path d="M${q.join('L')}" fill="none" stroke="#2E2E36" stroke-width="1.2"/>`; }
  { const q = []; for (let i = 0; i <= 96; i++) { const p = 2 * Math.PI * i / 96; let b = [Math.sin(th) * Math.cos(p), Math.sin(th) * Math.sin(p), Math.cos(th)]; b = rotY(b, 25 * DEG * s.glat); b = rotX(b, -25 * DEG * s.glong); const [x, y] = sphProj(b); q.push(x.toFixed(1) + ',' + y.toFixed(1)); } sphere += `<path d="M${q.join('L')}" fill="none" stroke="#A4A4B2" stroke-width="3.5"/>`; }
  basePts(th, s.slide * 22.5 * DEG, s.glat, s.glong).forEach((b, k) => { const [x, y, d] = sphProj(b); const c = hue(k).map((v) => Math.round(v * (d < 0 ? 1.0 : 0.6))); sphere += `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="${d < 0 ? 7 : 4.5}" fill="rgb(${c.join(',')})"/>`; });
  const gF = Math.hypot(s.glat, s.glong).toFixed(1);

  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">
<defs>
  <filter id="glow" x="-100%" y="-100%" width="300%" height="300%"><feGaussianBlur stdDeviation="7"/></filter>
  <radialGradient id="lampOff" cx="0.4" cy="0.35" r="0.7"><stop offset="0" stop-color="#26262B"/><stop offset="1" stop-color="#09090B"/></radialGradient>
  <radialGradient id="sph" cx="0.5" cy="0.5" r="0.5"><stop offset="0" stop-color="#050506"/><stop offset="1" stop-color="#0B0B0E"/></radialGradient>
  <linearGradient id="tachLit" gradientUnits="userSpaceOnUse" x1="${AX - ea}" y1="0" x2="${AX + ea}" y2="0"><stop offset="0" stop-color="#7FD8FF"/><stop offset="1" stop-color="#E8F7FF"/></linearGradient>
</defs>
<rect width="3840" height="2160" fill="#000"/>
${tach}
<g>${rings}</g>
${lamps}
${sphere}
<text x="${AX - 370}" y="${AY - 192}" font-family="Exo 2" font-weight="600" font-size="50" fill="#EEEAE2" text-anchor="end">${gF}<tspan font-size="32" fill="#767A82"> g</tspan></text>
<text x="${AX}" y="${AY - 130}" font-family="Exo 2" font-weight="800" font-size="214" fill="#F4F2EE" text-anchor="middle">${s.gear}</text>
<text x="${AX + 250}" y="${AY - 163}" font-family="Exo 2" font-weight="300" font-size="120" fill="#ECEAE6" text-anchor="middle" style="font-variant-numeric:tabular-nums">${s.speed}</text>
<text x="${AX + 580}" y="${AY - 262}" font-family="Barlow Semi Condensed" font-weight="600" font-size="28" fill="#767A82" text-anchor="middle" letter-spacing="3">PORSCHE</text>
</svg>`;
  const file = join(OUT, `hf_${s.name}.svg`);
  writeFileSync(file, svg);
  return { file, th: (th / DEG).toFixed(1), scale: scale.toFixed(1), segs: segs.length };
}

const base = { idle: 900, shiftRpm: 7600, maxRpm: 8500, glat: 0, glong: 0, thr: 0.3, limiter: false, strobeOn: false, slide: 0 };
const states = [
  { name: '01_idle_thin', gear: 1, rpm: 900, speed: 0, thr: 0.0 },
  { name: '02_cruise', gear: 4, rpm: 3600, speed: 112, thr: 0.3 },
  { name: '03_shift_fat', gear: 4, rpm: 7600, speed: 168, thr: 1.0, glong: 0.4 },
  { name: '04_lean_lateral', gear: 4, rpm: 4800, speed: 131, thr: 0.5, glat: 1.0 },
  { name: '05_lean_braking', gear: 3, rpm: 4400, speed: 104, thr: 0.0, glong: -1.0 },
  { name: '06_upshift_slide', gear: 5, rpm: 5300, speed: 171, thr: 0.8, slide: 0.5, glong: 0.3 },
  { name: '07_limiter', gear: 5, rpm: 7900, speed: 214, thr: 1.0, limiter: true, strobeOn: true, glong: 0.3 },
];
for (const st of states) console.log(JSON.stringify(board({ ...base, ...st })));
