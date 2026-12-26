// HyperbolicTiles board round 1 (orch-abstract, 2026-12-09). Scratch generator, not repo code.
// {p,q} tiling built by reflecting the central p-gon across its edges (geodesic circle inversion) in the
// Poincare disc; the felt force translates the plane by the Mobius map M(z) = (z + a)/(1 + conj(a) z),
// a = tanh(d/2) e^{i phi}, d = ease(|g|) (1.2 per g to 1.2 g, then 1.44 + 0.36 tanh((g - 1.2)/0.3)).
// Klein disc: K(z) = 2z / (1 + |z|^2), edges straight chords. Layout: RESEARCH.md "Research-ahead check".
import { writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const OUT = dirname(fileURLToPath(import.meta.url));
const AX = 1920, AY = 1835, DEG = Math.PI / 180;
const SHIFT = '#FF5A1F';
const DR = 200;                 // Poincare disc radius px
const DRK = 140;                // Klein disc radius px: subordinate (round-1 finding Q5)
const DCY = AY - 40;            // disc centre y
const DX = [AX - 430, AX + 430]; // Poincare left, Klein right

// complex helpers
const C = (x, y) => [x, y];
const add = (a, b) => [a[0] + b[0], a[1] + b[1]];
const sub = (a, b) => [a[0] - b[0], a[1] - b[1]];
const mul = (a, b) => [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]];
const conj = (a) => [a[0], -a[1]];
const abs2 = (a) => a[0] * a[0] + a[1] * a[1];
const div = (a, b) => { const d = abs2(b); return [(a[0] * b[0] + a[1] * b[1]) / d, (a[1] * b[0] - a[0] * b[1]) / d]; };
const mob = (z, a) => div(add(z, a), add([1, 0], mul(conj(a), z)));
const mobInv = (z, a) => mob(z, [-a[0], -a[1]]);

function qFor(p) { for (let q = 3; ; q++) if ((p - 2) * (q - 2) > 4) return q; }

// Reflect z across the geodesic through u and v.
function reflect(z, u, v) {
  const det = u[0] * v[1] - u[1] * v[0];
  if (Math.abs(det) < 1e-12) { // diameter: reflect across the line through 0 and u (or v)
    const d = abs2(u) > abs2(v) ? u : v; const l = Math.sqrt(abs2(d)); const n = [d[0] / l, d[1] / l];
    const k = z[0] * n[0] + z[1] * n[1]; return [2 * k * n[0] - z[0], 2 * k * n[1] - z[1]];
  }
  const bu = (abs2(u) + 1) / 2, bv = (abs2(v) + 1) / 2;
  const c = [(bu * v[1] - bv * u[1]) / det, (u[0] * bv - v[0] * bu) / det];
  const r2 = abs2(c) - 1; const w = sub(z, c); const s = r2 / abs2(w);
  return [c[0] + w[0] * s, c[1] + w[1] * s];
}

const tilingCache = new Map();
function tiling(p) {
  if (tilingCache.has(p)) return tilingCache.get(p);
  const q = qFor(p);
  const R = Math.acosh(1 / (Math.tan(Math.PI / p) * Math.tan(Math.PI / q)));
  const r0 = Math.tanh(R / 2);
  const v0 = []; for (let k = 0; k < p; k++) { const t = (2 * Math.PI * k) / p + Math.PI / 2 + Math.PI / p; v0.push([r0 * Math.cos(t), r0 * Math.sin(t)]); }
  const key = (z) => `${Math.round(z[0] * 2e4)},${Math.round(z[1] * 2e4)}`;
  const tiles = [{ c: [0, 0], v: v0 }]; const seen = new Set([key([0, 0])]);
  const LIM = Math.tanh(6.2 / 2); // keep tiles whose centre is within hyperbolic distance 6.2
  for (let i = 0; i < tiles.length && tiles.length < 9000; i++) {
    const t = tiles[i];
    for (let k = 0; k < p; k++) {
      const u = t.v[k], v = t.v[(k + 1) % p];
      const c = reflect(t.c, u, v);
      if (Math.sqrt(abs2(c)) > LIM) continue;
      const kk = key(c); if (seen.has(kk)) continue; seen.add(kk);
      tiles.push({ c, v: t.v.map((z) => reflect(z, u, v)) });
    }
  }
  // unique edges
  const edges = []; const es = new Set();
  for (const t of tiles) for (let k = 0; k < p; k++) {
    const u = t.v[k], v = t.v[(k + 1) % p]; const m = [(u[0] + v[0]) / 2, (u[1] + v[1]) / 2];
    const kk = key(m); if (es.has(kk)) continue; es.add(kk); edges.push([u, v]);
  }
  const out = { p, q, edges, tiles: tiles.length };
  tilingCache.set(p, out); return out;
}

const ease = (g) => (g <= 1.2 ? 1.2 * g : 1.44 + 0.36 * Math.tanh((g - 1.2) / 0.3));
const K = (z) => { const s = 2 / (1 + abs2(z)); return [z[0] * s, z[1] * s]; };

function discs(s) {
  const p = Math.max(1, s.gear) + 2; const T = tiling(p);
  const g = Math.hypot(s.glat, s.glong); const d = ease(g);
  // the plane slides toward the side the car is pushed: +lat to the right, braking (glong < 0) forward = up
  const dir = g > 1e-9 ? [s.glat / g, s.glong / g] : [1, 0]; // y down on screen: glong<0 -> negative y = up
  const ta = Math.tanh(d / 2); const a = [ta * dir[0], ta * dir[1]];
  const edgeA = 0.18 + 0.12 * s.thr; // peak about 0.19 luminance (static-cap finding)
  let P = '', Kl = ''; let nP = 0, nK = 0;
  for (const [u0, v0] of T.edges) {
    const u = mob(u0, a), v = mob(v0, a);
    // Poincare geodesic as a polyline: move u to 0, the geodesic is the segment 0..w, map back.
    const w = mobInv(v, u);
    const pts = []; const N = 14;
    for (let i = 0; i <= N; i++) { const t = i / N; pts.push(mob([w[0] * t, w[1] * t], u)); }
    const chordPx = Math.sqrt(abs2(sub(u, v))) * DR;
    const m = pts[N >> 1]; const cf = 1 - abs2(m);
    if (chordPx >= 9 && Math.sqrt(abs2(m)) < 0.995) {
      const wpx = (0.7 + 3.0 * cf).toFixed(2);
      P += `<path d="M${pts.map((z) => `${(DX[0] + z[0] * DR).toFixed(1)},${(DCY + z[1] * DR).toFixed(1)}`).join('L')}" stroke-width="${wpx}"/>`;
      nP++;
    }
    const ku = K(u), kv = K(v); const kc = Math.sqrt(abs2(sub(ku, kv))) * DRK;
    const km = K(m); const kcf = Math.sqrt(Math.max(0, 1 - abs2(km)));
    if (kc >= 3 && Math.sqrt(abs2(km)) < 0.995) {
      Kl += `<line x1="${(DX[1] + ku[0] * DRK).toFixed(1)}" y1="${(DCY + ku[1] * DRK).toFixed(1)}" x2="${(DX[1] + kv[0] * DRK).toFixed(1)}" y2="${(DCY + kv[1] * DRK).toFixed(1)}" stroke-width="${(0.6 + 2.0 * kcf).toFixed(2)}"/>`;
      nK++;
    }
  }
  // the middle tile's centre after the slide: 0 -> a
  const mid = [Math.sqrt(abs2(a)), Math.sqrt(abs2(K(a)))];
  return { P, Kl, edgeA, nP, nK, p, q: T.q, d, mid, a };
}

function board(s) {
  const D = discs(s);
  const ink = '#A8DCFF';
  let face = '';
  for (let i = 0; i < 2; i++) {
    face += `<circle cx="${DX[i]}" cy="${DCY}" r="${i ? DRK : DR}" fill="url(#face)"/>`;
  }
  const tiles = `<g mask="url(#fadeP)" fill="none" stroke="${ink}" stroke-opacity="${D.edgeA.toFixed(3)}" stroke-linecap="round" stroke-linejoin="round">${D.P}</g>
<g mask="url(#fadeK)" fill="none" stroke="${ink}" stroke-opacity="${D.edgeA.toFixed(3)}" stroke-linecap="round">${D.Kl}</g>`;
  // the middle tile marker: a faint dot at the slid origin, same in both models
  const mk = `<circle cx="${(DX[0] + D.a[0] * DR).toFixed(1)}" cy="${(DCY + D.a[1] * DR).toFixed(1)}" r="3" fill="${ink}" opacity="0.5"/>` +
    (() => { const k = K(D.a); return `<circle cx="${(DX[1] + k[0] * DRK).toFixed(1)}" cy="${(DCY + k[1] * DRK).toFixed(1)}" r="3" fill="${ink}" opacity="0.5"/>`; })();

  // rims: thin machined ring + 270-degree rev arc at R 210 (open 90 degrees toward the lane)
  const RAs = [210, 150], RA = 210, atShift = s.rpm >= s.shiftRpm || s.limiter; const tf = Math.min(1, s.rpm / s.maxRpm);
  const arcPath = (cx, side, f0, f1) => { const RA = side < 0 ? RAs[0] : RAs[1]; const q = []; for (let i = 0; i <= 90; i++) { const f = f0 + (f1 - f0) * i / 90; const t = (side < 0 ? 45 + 270 * f : 135 - 270 * f) * DEG; q.push(`${(cx + RA * Math.cos(t)).toFixed(1)},${(DCY + RA * Math.sin(t)).toFixed(1)}`); } return 'M' + q.join('L'); };
  let rims = '';
  [-1, 1].forEach((side, i) => {
    const cx = DX[i];
    const RA = RAs[i]; rims += `<circle cx="${cx}" cy="${DCY}" r="${(i ? DRK : DR) + 1}" fill="none" stroke="url(#ring)" stroke-width="2.2"/>`;
    rims += `<path d="${arcPath(cx, side, 0, 1)}" fill="none" stroke="#1C1C20" stroke-width="7" stroke-linecap="round"/>`;
    rims += `<path d="${arcPath(cx, side, 0, Math.max(0.004, tf))}" fill="none" stroke="${atShift ? SHIFT : (side < 0 ? 'url(#litL)' : 'url(#litR)')}" stroke-width="7" stroke-linecap="round"/>`;
    const fs = s.shiftRpm / s.maxRpm; const t = (side < 0 ? 45 + 270 * fs : 135 - 270 * fs) * DEG;
    rims += `<line x1="${(cx + (RA - 9) * Math.cos(t)).toFixed(1)}" y1="${(DCY + (RA - 9) * Math.sin(t)).toFixed(1)}" x2="${(cx + (RA + 9) * Math.cos(t)).toFixed(1)}" y2="${(DCY + (RA + 9) * Math.sin(t)).toFixed(1)}" stroke="${SHIFT}" stroke-width="3"/>`;
    for (let k = 0; k <= Math.floor(s.maxRpm / 1000); k++) {
      const f = k * 1000 / s.maxRpm; const tt = (side < 0 ? 45 + 270 * f : 135 - 270 * f) * DEG;
      rims += `<line x1="${(cx + (RA + 6) * Math.cos(tt)).toFixed(1)}" y1="${(DCY + (RA + 6) * Math.sin(tt)).toFixed(1)}" x2="${(cx + (RA + 13) * Math.cos(tt)).toFixed(1)}" y2="${(DCY + (RA + 13) * Math.sin(tt)).toFixed(1)}" stroke="#767A82" stroke-width="2"/>`;
      if (side < 0 && k >= 3 && k <= 7) rims += `<text x="${(cx + 240 * Math.cos(tt)).toFixed(1)}" y="${(DCY + 240 * Math.sin(tt) + 12).toFixed(1)}" font-family="Barlow Semi Condensed" font-weight="500" font-size="34" fill="#767A82" text-anchor="middle">${k}</text>`;
    }
  });

  // lamp brackets: R 232 round each disc, 24-degree steps, facing the lane; fill from the ends to the middle
  const lf = Math.max(0, Math.min(1, (s.rpm - s.shiftRpm * 0.8) / (s.shiftRpm * 0.2)));
  const stages = s.limiter ? 5 : Math.floor(lf * 5 + 1e-6);
  const order = [-44, 44, -22, 22, 0]; const stageCol = ['#7FD8FF', '#7FD8FF', '#FFC861', '#FF9A3D', SHIFT]; // inside the arc's open 90 degrees (±45) const stageCol = ['#7FD8FF', '#7FD8FF', '#FFC861', '#FF9A3D', SHIFT];
  let lamps = '';
  order.forEach((ang, j) => {
    for (const side of [-1, 1]) {
      const cx = side < 0 ? DX[0] : DX[1]; const t = (side < 0 ? ang : 180 - ang) * DEG;
      const a2 = (side < 0 ? -1 : 1) * [45, 36, 27, 18, 9][j]; /* one arc of ten over the gear, filling outside-in */ const x = AX + 260 * Math.sin(a2 * DEG), y = AY + 40 - 260 * Math.cos(a2 * DEG);
      const lit = s.limiter ? s.strobeOn : j < stages; const col = s.limiter ? SHIFT : stageCol[j];
      if (lit) lamps += `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="20" fill="${col}" opacity="0.3" filter="url(#glow)"/><circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="14" fill="${col}"/>`;
      else lamps += `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="14" fill="url(#lampOff)" stroke="#2C2C32" stroke-width="1.2"/>`;
    }
  });

  const gearTxt = s.gear === 0 ? 'N' : String(s.gear);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">
<defs>
  <filter id="glow" x="-100%" y="-100%" width="300%" height="300%"><feGaussianBlur stdDeviation="7"/></filter>
  <radialGradient id="lampOff" cx="0.4" cy="0.35" r="0.7"><stop offset="0" stop-color="#26262B"/><stop offset="1" stop-color="#09090B"/></radialGradient>
  <radialGradient id="face" cx="0.5" cy="0.5" r="0.5"><stop offset="0" stop-color="#07080A"/><stop offset="0.92" stop-color="#040405"/><stop offset="1" stop-color="#000"/></radialGradient>
  <radialGradient id="fadeG" cx="0.5" cy="0.5" r="0.5"><stop offset="0.9" stop-color="#fff"/><stop offset="1" stop-color="#000"/></radialGradient>
  <mask id="fadeP" maskUnits="userSpaceOnUse" x="0" y="0" width="3840" height="2160"><circle cx="${DX[0]}" cy="${DCY}" r="${DR}" fill="url(#fadeG)"/></mask>
  <radialGradient id="fadeGK" cx="0.5" cy="0.5" r="0.5"><stop offset="0.96" stop-color="#fff"/><stop offset="1" stop-color="#000"/></radialGradient>
  <mask id="fadeK" maskUnits="userSpaceOnUse" x="0" y="0" width="3840" height="2160"><circle cx="${DX[1]}" cy="${DCY}" r="${DRK}" fill="url(#fadeGK)"/></mask>
  <linearGradient id="ring" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#5A5E66"/><stop offset="0.5" stop-color="#1E1F23"/><stop offset="1" stop-color="#3A3C42"/></linearGradient>
  <linearGradient id="litL" gradientUnits="userSpaceOnUse" x1="${DX[0] + 150}" y1="${DCY + 150}" x2="${DX[0] + 150}" y2="${DCY - 150}"><stop offset="0" stop-color="#7FD8FF"/><stop offset="1" stop-color="#E8F7FF"/></linearGradient>
  <linearGradient id="litR" gradientUnits="userSpaceOnUse" x1="${DX[1] - 150}" y1="${DCY + 150}" x2="${DX[1] - 150}" y2="${DCY - 150}"><stop offset="0" stop-color="#7FD8FF"/><stop offset="1" stop-color="#E8F7FF"/></linearGradient>
</defs>
<rect width="3840" height="2160" fill="#000"/>
${face}
${tiles}
${mk}
${rims}
${lamps}
<text x="${AX}" y="${AY + 15}" font-family="Exo 2" font-weight="800" font-size="243" fill="#F4F2EE" text-anchor="middle">${gearTxt}</text>
<text x="${AX}" y="${AY + 158}" font-family="Exo 2" font-weight="300" font-size="137" fill="#ECEAE6" text-anchor="middle" style="font-variant-numeric:tabular-nums">${s.speed}</text>
<text x="${DX[0]}" y="${AY + 226}" font-family="Barlow Semi Condensed" font-weight="600" font-size="30" fill="#767A82" text-anchor="middle" letter-spacing="3">POINCARÉ  {${D.p},${D.q}}</text>
<text x="${DX[1]}" y="${AY + 226}" font-family="Barlow Semi Condensed" font-weight="600" font-size="30" fill="#767A82" text-anchor="middle" letter-spacing="3">KLEIN  {${D.p},${D.q}}</text>
<text x="${AX}" y="${AY + 222}" font-family="Barlow Semi Condensed" font-weight="700" font-size="34" fill="#767A82" text-anchor="middle" letter-spacing="4">PORSCHE</text>
</svg>`;
  const file = join(OUT, `ht_${s.name}.svg`);
  writeFileSync(file, svg);
  return { name: s.name, pq: `{${D.p},${D.q}}`, d: D.d.toFixed(3), midP: D.mid[0].toFixed(3), midK: D.mid[1].toFixed(3), edgesP: D.nP, edgesK: D.nK };
}

const base = { shiftRpm: 7600, maxRpm: 8500, glat: 0, glong: 0, thr: 0.3, limiter: false, strobeOn: false };
const states = [
  { name: '01_rest_g4', gear: 4, rpm: 3200, speed: 88, thr: 0.2 },
  { name: '02_g4_half_g', gear: 4, rpm: 4600, speed: 104, thr: 0.5, glat: 0.5 },
  { name: '03_g4_1g', gear: 4, rpm: 5200, speed: 112, thr: 0.6, glat: 1.0 },
  { name: '04_g4_limit', gear: 4, rpm: 5600, speed: 118, thr: 0.7, glat: 1.6, glong: -0.8 },
  { name: '05_g1_triangles', gear: 1, rpm: 6900, speed: 34, thr: 1.0, glong: 0.4 },
  { name: '06_g6_braking', gear: 6, rpm: 4100, speed: 163, thr: 0.0, glong: -1.0 },
  { name: '07_limiter_g5', gear: 5, rpm: 7900, speed: 188, thr: 1.0, glong: 0.3, limiter: true, strobeOn: true },
];
for (const st of states) console.log(JSON.stringify(board({ ...base, ...st })));
