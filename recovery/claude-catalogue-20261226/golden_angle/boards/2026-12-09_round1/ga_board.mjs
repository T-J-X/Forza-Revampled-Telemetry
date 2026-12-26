// GoldenAngle board round 1 (orch-abstract, 2026-12-09). Scratch generator, not repo code.
// Layout: RESEARCH.md "Layout that is not the shared skeleton" (sunflower head: gear in the centre,
// speed in the stem keyhole, shift lights as ray florets on the upper rim, tach on the lower rim).
import { writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const OUT = dirname(fileURLToPath(import.meta.url));
const SHIFT = '#FF5A1F';
const DEG = Math.PI / 180;
const GOLD = 137.50776405;

// Seed colour by n mod 21 (one spiral family) through the palette ramp primary -> secondary -> accent.
const RAMP = [[255, 196, 92], [255, 140, 70], [120, 200, 255]];
function seedCol(n, k) {
  const t = (n % 21) / 20;
  const [a, b, u] = t < 0.5 ? [RAMP[0], RAMP[1], t * 2] : [RAMP[1], RAMP[2], (t - 0.5) * 2];
  return a.map((v, i) => Math.round((v + (b[i] - v) * u) * k));
}
const rgb = (c) => `rgb(${c[0]},${c[1]},${c[2]})`;

function cfg(view) {
  return view === 'hood'
    ? { AX: 1920, AY: 1760, O: [0, -45], core: 80, gearFont: 182, gearBase: 19, stem: { w: 240, h: 84, cy: 76 }, speedFont: 92, speedBase: 108,
        ell: { cx: 0, cy: -20, a: 750, b: 150 }, petal: { L: 34, W: 16, gap: 12, t0: 197, t1: 343 }, tach: { off: 14, t0: 165, t1: 15, font: 34, out: 20 },
        power: [820, -20, 46], logo: [-820, -20], nMax: 1593 }
    : { AX: 1920, AY: 1835, O: [0, -40], core: 100, gearFont: 228, gearBase: 40, stem: { w: 280, h: 104, cy: 118 }, speedFont: 120, speedBase: 160,
        ell: { cx: 0, cy: -20, a: 560, b: 200 }, petal: { L: 44, W: 18, gap: 14, t0: 200, t1: 340 }, tach: { off: 16, t0: 160, t1: 20, font: 40, out: 26 },
        power: [672, -20, 60], logo: [-672, -20], nMax: 888 };
}

function ellPt(e, t, off = 0) {
  const x = e.cx + e.a * Math.cos(t * DEG), y = e.cy + e.b * Math.sin(t * DEG);
  const nx = Math.cos(t * DEG) / e.a, ny = Math.sin(t * DEG) / e.b, l = Math.hypot(nx, ny);
  return [x + (off * nx) / l, y + (off * ny) / l, Math.atan2(ny, nx)];
}
// Parameters spaced evenly in arc length between t0 and t1.
function evenT(e, t0, t1, k) {
  const N = 2000, acc = [0]; let prev = ellPt(e, t0);
  for (let i = 1; i <= N; i++) { const p = ellPt(e, t0 + ((t1 - t0) * i) / N); acc.push(acc[i - 1] + Math.hypot(p[0] - prev[0], p[1] - prev[1])); prev = p; }
  const out = [];
  for (let j = 0; j < k; j++) {
    const target = (acc[N] * (j + 0.5)) / k; let i = acc.findIndex((v) => v >= target);
    out.push(t0 + ((t1 - t0) * i) / N);
  }
  return out;
}

function inKeyhole(x, y, C, pad) {
  const [ox, oy] = C.O;
  if (Math.hypot(x - ox, y - oy) < C.core + pad) return true;
  const s = C.stem, r = s.h / 2, hx = s.w / 2 - r;
  const dx = Math.max(Math.abs(x) - hx, 0), dy = y - s.cy;
  if (Math.hypot(dx, dy) < r + pad) return true;
  if (Math.abs(x) < s.w / 2 + pad && y > oy && y < s.cy) return Math.abs(x) < Math.max(r, 60) + pad; // neck
  return false;
}

function board(s) {
  const C = cfg(s.view || 'cockpit');
  const { AX, AY } = C;
  const X = (x) => (AX + x).toFixed(1), Y = (y) => (AY + y).toFixed(1);
  const c = 20 * (1 + 0.06 * s.glong);
  const ang = GOLD + 0.25 * s.glat;
  const e = C.ell;
  const frac = Math.min(1, Math.max(0, (s.rpm - s.idle) / (s.maxRpm - s.idle)));
  const atShift = s.rpm >= s.shiftRpm;

  // Seeds.
  const vis = [];
  for (let n = 1; n <= C.nMax; n++) {
    const r = c * Math.sqrt(n), th = n * ang * DEG;
    const x = C.O[0] + r * Math.cos(th), y = C.O[1] - r * Math.sin(th);
    if (((x - e.cx) / e.a) ** 2 + ((y - e.cy) / e.b) ** 2 > 1) continue;
    if (inKeyhole(x, y, C, 17 + 13)) continue;
    vis.push([n, x, y]);
  }
  const litCount = Math.round(frac * vis.length);
  let seeds = '';
  vis.forEach(([n, x, y], i) => {
    const lit = i < litCount;
    if (lit) {
      const k = 0.55 + 0.45 * s.thr;
      const col = atShift ? [255, 90, 31].map((v) => Math.round(v * 0.75)) : seedCol(n, k * 0.78);
      seeds += `<circle cx="${X(x)}" cy="${Y(y)}" r="16" fill="${rgb(col)}" opacity="0.16" filter="url(#glow)"/>`;
      seeds += `<circle cx="${X(x)}" cy="${Y(y)}" r="12.5" fill="${rgb(col)}"/><circle cx="${X(x)}" cy="${Y(y)}" r="12.5" fill="url(#dome)"/>`;
    } else {
      seeds += `<circle cx="${X(x)}" cy="${Y(y)}" r="12.5" fill="url(#beadOff)"/><circle cx="${(AX + x - 4).toFixed(1)}" cy="${(AY + y - 4).toFixed(1)}" r="2.4" fill="#4A463F" opacity="0.7"/>`;
    }
  });

  // Ray-floret petals on the upper rim, fill outside-in.
  const P = C.petal;
  const ts = evenT(e, P.t0, P.t1, 10);
  const lf = Math.max(0, Math.min(1, (s.rpm - s.shiftRpm * 0.8) / (s.shiftRpm * 0.2)));
  const pairsLit = s.limiter ? 5 : Math.floor(lf * 5 + 1e-6);
  const pairCol = ['#FFD27A', '#FFD27A', '#FFB45A', '#FF8A3D', SHIFT];
  let petals = '';
  ts.forEach((t, i) => {
    const [px, py, nrm] = ellPt(e, t, P.gap + P.L / 2);
    const rot = (nrm / DEG) + 90;
    const pair = Math.min(i, 9 - i);
    const lit = s.limiter ? s.strobeOn : pair < pairsLit;
    const col = s.limiter ? SHIFT : pairCol[pair];
    const body = `<rect x="${-P.W / 2}" y="${-P.L / 2}" width="${P.W}" height="${P.L}" rx="${P.W / 2}"`;
    petals += `<g transform="translate(${X(px)},${Y(py)}) rotate(${rot.toFixed(2)})">`;
    if (lit) petals += `${body} fill="${col}" opacity="0.35" filter="url(#glow)"/>${body} fill="${col}"/><rect x="${-P.W / 2 + 4}" y="${-P.L / 2 + 4}" width="${P.W / 2 - 3}" height="${P.L - 12}" rx="3" fill="#fff" opacity="0.35"/>`;
    else petals += `${body} fill="url(#petalOff)" stroke="#2E2A25" stroke-width="1.2"/><rect x="${-P.W / 2 + 4}" y="${-P.L / 2 + 5}" width="3" height="${P.L - 14}" rx="1.5" fill="#4A463F" opacity="0.7"/>`;
    petals += '</g>';
  });

  // Tach ribbon on the lower rim, lit from the left (t0 -> t1 decreasing through 90).
  const T = C.tach; const eT = { ...e, a: e.a + T.off, b: e.b + T.off };
  const ribbon = (f0, f1) => { const pts = []; for (let i = 0; i <= 120; i++) { const t = T.t0 + (T.t1 - T.t0) * (f0 + (f1 - f0) * (i / 120)); const p = ellPt(eT, t); pts.push(X(p[0]) + ',' + Y(p[1])); } return 'M' + pts.join('L'); };
  let tach = `<path d="${ribbon(0, 1)}" fill="none" stroke="#1C1A17" stroke-width="8" stroke-linecap="round"/>`;
  tach += `<path d="${ribbon(0, Math.max(0.003, frac))}" fill="none" stroke="${atShift ? SHIFT : 'url(#tachLit)'}" stroke-width="8" stroke-linecap="round"/>`;
  const sf = (s.shiftRpm - s.idle) / (s.maxRpm - s.idle);
  { const t = T.t0 + (T.t1 - T.t0) * sf; const a = ellPt(eT, t, -10), b = ellPt(eT, t, 10); tach += `<line x1="${X(a[0])}" y1="${Y(a[1])}" x2="${X(b[0])}" y2="${Y(b[1])}" stroke="${SHIFT}" stroke-width="3"/>`; }
  for (let k = 0; k <= Math.floor(s.maxRpm / 1000); k++) {
    const fk = (k * 1000 - s.idle) / (s.maxRpm - s.idle); if (fk < 0) continue;
    const t = T.t0 + (T.t1 - T.t0) * fk; const a = ellPt(eT, t, 6), b = ellPt(eT, t, 12), q = ellPt(eT, t, T.out);
    tach += `<line x1="${X(a[0])}" y1="${Y(a[1])}" x2="${X(b[0])}" y2="${Y(b[1])}" stroke="#767A82" stroke-width="2"/>`;
    tach += `<text x="${X(q[0])}" y="${Y(q[1] + T.font * 0.36)}" font-family="Barlow Semi Condensed" font-weight="500" font-size="${T.font}" fill="#767A82" text-anchor="middle">${k}</text>`;
  }

  // Keyhole: core + stem as one true-black clearing.
  const st = C.stem, r = st.h / 2;
  const keyhole = `<circle cx="${X(C.O[0])}" cy="${Y(C.O[1])}" r="${C.core}" fill="#000"/><rect x="${X(-st.w / 2)}" y="${Y(st.cy - r)}" width="${st.w}" height="${st.h}" rx="${r}" fill="#000"/><rect x="${X(-r)}" y="${Y(C.O[1])}" width="${2 * r}" height="${st.cy - C.O[1]}" fill="#000"/>`;
  const [pwx, pwy, pwf] = C.power;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">
<defs>
  <filter id="glow" x="-100%" y="-100%" width="300%" height="300%"><feGaussianBlur stdDeviation="6"/></filter>
  <radialGradient id="dome" cx="0.38" cy="0.32" r="0.75"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.55"/><stop offset="0.35" stop-color="#FFFFFF" stop-opacity="0.08"/><stop offset="0.8" stop-color="#000" stop-opacity="0.1"/><stop offset="1" stop-color="#000" stop-opacity="0.45"/></radialGradient>
  <radialGradient id="beadOff" cx="0.4" cy="0.35" r="0.7"><stop offset="0" stop-color="#22201C"/><stop offset="1" stop-color="#0A0908"/></radialGradient>
  <linearGradient id="petalOff" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#24211D"/><stop offset="1" stop-color="#0B0A09"/></linearGradient>
  <linearGradient id="tachLit" gradientUnits="userSpaceOnUse" x1="${AX - e.a}" y1="0" x2="${AX + e.a}" y2="0"><stop offset="0" stop-color="#FFD27A"/><stop offset="1" stop-color="#FFF3D9"/></linearGradient>
</defs>
<rect width="3840" height="2160" fill="#000"/>
${seeds}
${keyhole}
${petals}
${tach}
<text x="${X(C.O[0])}" y="${Y(C.gearBase)}" font-family="Exo 2" font-weight="800" font-size="${C.gearFont}" fill="#F4F2EE" text-anchor="middle">${s.gear}</text>
<text x="${X(0)}" y="${Y(C.speedBase)}" font-family="Exo 2" font-weight="300" font-size="${C.speedFont}" fill="#ECEAE6" text-anchor="middle" style="font-variant-numeric:tabular-nums">${s.speed}</text>
<text x="${X(pwx)}" y="${Y(pwy + pwf * 0.36)}" font-family="Exo 2" font-weight="600" font-size="${pwf}" fill="#F4F2EC" text-anchor="middle">${s.power}</text>
<text x="${X(pwx)}" y="${Y(pwy + pwf * 0.36 + 34)}" font-family="Barlow Semi Condensed" font-weight="600" font-size="26" fill="#767A82" text-anchor="middle" letter-spacing="2">kW</text>
<text x="${X(C.logo[0])}" y="${Y(C.logo[1] + 10)}" font-family="Barlow Semi Condensed" font-weight="600" font-size="28" fill="#767A82" text-anchor="middle" letter-spacing="3">PORSCHE</text>
</svg>`;
  const file = join(OUT, `ga_${s.name}.svg`);
  writeFileSync(file, svg);
  return { file, visible: vis.length, lit: litCount };
}

const base = { idle: 900, shiftRpm: 7600, maxRpm: 8500, glat: 0, glong: 0, thr: 0.3, limiter: false, strobeOn: false, power: 0 };
const states = [
  { name: '01_rest', gear: 3, rpm: 3600, speed: 92, thr: 0.25, power: 88 },
  { name: '02_lat_0p5', gear: 4, rpm: 4800, speed: 134, thr: 0.5, glat: 0.5, power: 160 },
  { name: '03_lat_1p0', gear: 4, rpm: 5200, speed: 142, thr: 0.6, glat: 1.0, power: 205 },
  { name: '04_lat_m0p21', gear: 3, rpm: 4400, speed: 101, thr: 0.4, glat: -0.21, power: 120 },
  { name: '05_braking', gear: 5, rpm: 4100, speed: 176, thr: 0.0, glong: -1.0, power: 0 },
  { name: '06_limiter', gear: 5, rpm: 7900, speed: 238, thr: 1.0, limiter: true, strobeOn: true, glong: 0.3, power: 378 },
  { name: '07_hood_rest', gear: 3, rpm: 3600, speed: 92, thr: 0.25, power: 88, view: 'hood' },
];
for (const st of states) console.log(JSON.stringify(board({ ...base, ...st })));
