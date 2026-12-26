// KaleidoscopeMirror board round 1 (orch-abstract, 2026-12-09). Scratch generator, not repo code.
// Layout: RESEARCH.md "Layout that is not the shared skeleton" (one round instrument, O = (0, -45)).
import { writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const OUT = dirname(fileURLToPath(import.meta.url));
const AX = 1920, AY = 1835;
const OX = AX, OY = AY - 45;                // instrument centre
const RCORE = 125, RFIG = 210, RRING = 220, RARC = 234, RLAMP = 250, RNUM = 262;
const REFL = 0.86;                          // bare aluminium at grazing incidence (pre-research)
const SHIFT = '#FF5A1F';
const DEG = Math.PI / 180;

// Palette roles -> absorption filters (transmission per channel). Defaults: primary cyan, secondary amber, accent magenta.
const FILTERS = { p: [0.30, 0.78, 0.95], s: [0.98, 0.70, 0.22], a: [0.92, 0.32, 0.62] };
// Eight chips: pivot offset from 6 o'clock (deg), pivot radius, length (m), filter, shape (radius jitter seed).
const CHIPS = [
  { d: -4, rp: 140, L: 0.25, f: 'p', sz: 30, seed: 1 },
  { d: 7, rp: 150, L: 0.36, f: 's', sz: 26, seed: 2 },
  { d: -14, rp: 165, L: 0.50, f: 'a', sz: 34, seed: 3 },
  { d: 2, rp: 172, L: 0.62, f: 's', sz: 22, seed: 4 },
  { d: 15, rp: 178, L: 0.75, f: 'p', sz: 30, seed: 5 },
  { d: -24, rp: 185, L: 0.88, f: 's', sz: 24, seed: 6 },
  { d: -6, rp: 190, L: 1.0, f: 'a', sz: 28, seed: 7 },
  { d: 26, rp: 160, L: 0.42, f: 'p', sz: 20, seed: 8 },
];

function rnd(seed) { let s = seed * 9301 + 49297; return () => ((s = (s * 9301 + 49297) % 233280) / 233280); }

// A cut-glass shard: 5-7 vertices round its centre.
function shard(c, sz, seed, rot) {
  const r = rnd(seed); const n = 5 + Math.floor(r() * 3); const pts = [];
  for (let i = 0; i < n; i++) {
    const a = rot + (i / n) * Math.PI * 2 + (r() - 0.5) * 0.6;
    const rr = sz * (0.65 + 0.5 * r());
    pts.push([c[0] + rr * Math.cos(a), c[1] + rr * Math.sin(a)]);
  }
  return pts;
}
const P = (pts) => 'M' + pts.map((p) => p[0].toFixed(1) + ',' + p[1].toFixed(1)).join('L') + 'Z';

// Chip pose in instrument coordinates (x right, y down, origin O). 6 o'clock = +y.
function chipPoly(ch, s) {
  const pa = (90 + ch.d) * DEG;                         // pivot direction (y down)
  const rp = ch.rp + 22 * s.glong;                     // slide along the arm with longitudinal force
  const pv = [rp * Math.cos(pa), rp * Math.sin(pa)];
  const T = 2 * Math.PI * Math.sqrt(ch.L / 9.81);      // pendulum period
  const full = Math.atan(s.glat);
  const lean = s.t === undefined ? full : full * (1 - Math.cos(Math.min(Math.PI, (2 * Math.PI * s.t) / T)) ) / 2 * 1.0;
  const hang = 10 + 28 * ch.L;                         // pivot to centre, px
  const dir = pa + lean;                               // rest: radially outward; leans with g_lat
  const c = [pv[0] + hang * Math.cos(dir), pv[1] + hang * Math.sin(dir)];
  return { poly: shard(c, ch.sz, ch.seed, lean + ch.seed), pv };
}

function arcPath(r, a0, a1) {           // angles in degrees, anticlockwise from 3 o'clock, up positive
  const p = (a) => [OX + r * Math.cos(a * DEG), OY - r * Math.sin(a * DEG)];
  const [x0, y0] = p(a0), [x1, y1] = p(a1);
  const large = Math.abs(a1 - a0) > 180 ? 1 : 0;
  return `M${x0.toFixed(1)},${y0.toFixed(1)}A${r},${r} 0 ${large} 0 ${x1.toFixed(1)},${y1.toFixed(1)}`;
}
// The U runs 138 -> 402 deg through 270 (bottom); in SVG, increasing math angle with y flipped = sweep 0.
function uPoint(r, frac) { const a = (138 + 264 * frac) * DEG; return [OX + r * Math.cos(a), OY - r * Math.sin(a)]; }
function uArc(r, f0, f1) {
  const a0 = 138 + 264 * f0, a1 = 138 + 264 * f1;
  const p = (a) => [OX + r * Math.cos(a * DEG), OY - r * Math.sin(a * DEG)];
  const [x0, y0] = p(a0), [x1, y1] = p(a1);
  return `M${x0.toFixed(1)},${y0.toFixed(1)}A${r},${r} 0 ${a1 - a0 > 180 ? 1 : 0} 0 ${x1.toFixed(1)},${y1.toFixed(1)}`;
}

function board(s) {
  const n = s.gear <= 0 ? 1 : s.gear;
  const half = 90 / n;                                  // wedge half-angle, deg
  const L = 0.12 + 0.55 * s.thr;                        // backlight level behind the chips (linear-ish)
  const lc = Math.round(255 * Math.pow(L * 0.6, 1 / 2.2));
  const light = `rgb(${lc},${Math.round(lc * 0.96)},${Math.round(lc * 0.9)})`;

  // The wedge contents (instrument coords, clipped to the wedge and the annulus).
  const w0 = (90 - half) * DEG, w1 = (90 + half) * DEG;
  const ri = RCORE, ro = RFIG; const wedge = `M${(ri * Math.cos(w0)).toFixed(2)},${(ri * Math.sin(w0)).toFixed(2)}L${(ro * Math.cos(w0)).toFixed(2)},${(ro * Math.sin(w0)).toFixed(2)}A${ro},${ro} 0 ${2 * half > 180 ? 1 : 0} 1 ${(ro * Math.cos(w1)).toFixed(2)},${(ro * Math.sin(w1)).toFixed(2)}L${(ri * Math.cos(w1)).toFixed(2)},${(ri * Math.sin(w1)).toFixed(2)}A${ri},${ri} 0 ${2 * half > 180 ? 1 : 0} 0 ${(ri * Math.cos(w0)).toFixed(2)},${(ri * Math.sin(w0)).toFixed(2)}Z`;
  let chips = '', lit = '';
  for (const ch of CHIPS) {
    const { poly } = chipPoly(ch, s);
    const t = FILTERS[ch.f];
    const col = `rgb(${Math.round(255 * t[0])},${Math.round(255 * t[1])},${Math.round(255 * t[2])})`;
    lit += `<path d="${P(poly)}" fill="${light}"/>`;
    chips += `<path d="${P(poly)}" fill="${col}" style="mix-blend-mode:multiply"/>`;
    chips += `<path d="${P(poly)}" fill="none" stroke="#FFFFFF" stroke-opacity="0.18" stroke-width="1.6"/>`;
  }
  const content = `<g clip-path="url(#wedge)"><g style="isolation:isolate"><circle r="${RFIG}" fill="#050506"/>${lit}${chips}</g></g>`;

  // 2n copies, dimmed by REFL^bounces.
  let copies = '';
  for (let m = 0; m < n; m++) {
    const rot = (360 * m) / n;
    const bRot = 2 * Math.min(m, n - m);
    const bRef = Math.min(2 * m + 1, 2 * n - 2 * m - 1);
    copies += `<g transform="rotate(${rot.toFixed(3)})" opacity="${Math.pow(REFL, bRot).toFixed(3)}">${content.replace('url(#back)', 'url(#back)')}</g>`;
    if (n > 1 || true) {
      // reflection across the wedge's mirror at angle w1 (y-down): reflect then rotate
      const ang = 90 + half;
      copies += `<g transform="rotate(${rot.toFixed(3)}) rotate(${ang}) scale(1,-1) rotate(${-ang})" opacity="${Math.pow(REFL, bRef).toFixed(3)}">${content}</g>`;
    }
  }
  // Seams: 2n mirror lines, faint.
  let seams = '';
  for (let k = 0; k < 2 * n; k++) {
    const a = (90 + half + (180 * k) / n) * DEG;
    seams += `<line x1="${(RCORE * Math.cos(a)).toFixed(1)}" y1="${(RCORE * Math.sin(a)).toFixed(1)}" x2="${(RFIG * Math.cos(a)).toFixed(1)}" y2="${(RFIG * Math.sin(a)).toFixed(1)}" stroke="#000" stroke-opacity="0.55" stroke-width="1.4"/>`;
  }

  // Revs: the U arc, lit from the left.
  const frac = Math.min(1, s.rpm / s.maxRpm), sf = s.shiftRpm / s.maxRpm;
  const atShift = s.rpm >= s.shiftRpm;
  let arc = `<path d="${uArc(RARC, 0, 1)}" fill="none" stroke="#1C1A18" stroke-width="10" stroke-linecap="round"/>`;
  arc += `<path d="${uArc(RARC, 0, Math.max(0.002, frac))}" fill="none" stroke="${atShift ? SHIFT : 'url(#arcLit)'}" stroke-width="10" stroke-linecap="round"/>`;
  const [sx0, sy0] = uPoint(RARC - 12, sf), [sx1, sy1] = uPoint(RARC + 12, sf);
  arc += `<line x1="${sx0.toFixed(1)}" y1="${sy0.toFixed(1)}" x2="${sx1.toFixed(1)}" y2="${sy1.toFixed(1)}" stroke="${SHIFT}" stroke-width="3"/>`;
  for (let k = 0; k <= Math.floor(s.maxRpm / 1000); k++) {
    const fk = (k * 1000) / s.maxRpm; const a = 138 + 264 * fk;
    const [tx0, ty0] = uPoint(RARC + 7, fk), [tx1, ty1] = uPoint(RARC + 14, fk);
    arc += `<line x1="${tx0.toFixed(1)}" y1="${ty0.toFixed(1)}" x2="${tx1.toFixed(1)}" y2="${ty1.toFixed(1)}" stroke="#767A82" stroke-width="2"/>`;
    const am = ((a % 360) + 360) % 360;
    if (am > 240 && am < 300) continue;                // bottom 60 deg left to the force number
    const [nx, ny] = uPoint(RNUM + 8, fk);
    arc += `<text x="${nx.toFixed(1)}" y="${(ny + 11).toFixed(1)}" font-family="Barlow Semi Condensed" font-weight="500" font-size="30" fill="#767A82" text-anchor="middle">${k}</text>`;
  }

  // Lamps on the crown, 50..130 deg, fill outside-in.
  const lf = Math.max(0, Math.min(1, (s.rpm - s.shiftRpm * 0.8) / (s.shiftRpm * 0.2)));
  const pairsLit = s.limiter ? 5 : Math.floor(lf * 5 + 1e-6);
  const pairCol = ['#7FD8FF', '#7FD8FF', '#FFC861', '#FF9A3D', SHIFT];
  let lamps = '';
  for (let i = 0; i < 10; i++) {
    const a = (50 + i * (80 / 9)) * DEG;
    const x = OX + RLAMP * Math.cos(a), y = OY - RLAMP * Math.sin(a);
    const pair = Math.min(i, 9 - i);
    const lit = s.limiter ? s.strobeOn : pair < pairsLit;
    const col = s.limiter ? SHIFT : pairCol[pair];
    if (lit) {
      lamps += `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="17" fill="${col}" opacity="0.3" filter="url(#glow)"/>`;
      lamps += `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="11" fill="${col}"/><circle cx="${(x - 3).toFixed(1)}" cy="${(y - 4).toFixed(1)}" r="3.5" fill="#FFFFFF" opacity="0.6"/>`;
    } else {
      lamps += `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="11" fill="url(#lampOff)" stroke="#2C2C30" stroke-width="1.2"/><circle cx="${(x - 3).toFixed(1)}" cy="${(y - 4).toFixed(1)}" r="2.8" fill="#55555C" opacity="0.8"/>`;
    }
  }

  // Knurled eyepiece ring R 210..220.
  let knurl = '';
  for (let k = 0; k < 330; k++) {
    const a = (k / 330) * 2 * Math.PI;
    knurl += `<line x1="${(OX + 211 * Math.cos(a)).toFixed(1)}" y1="${(OY + 211 * Math.sin(a)).toFixed(1)}" x2="${(OX + 219 * Math.cos(a)).toFixed(1)}" y2="${(OY + 219 * Math.sin(a)).toFixed(1)}" stroke="#3A3A40" stroke-width="1.4"/>`;
  }

  const gearTxt = s.gear === 0 ? 'N' : String(s.gear);
  const gF = Math.hypot(s.glat, s.glong).toFixed(1);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">
<defs>
  <clipPath id="wedge"><path d="${wedge}"/></clipPath>
  <radialGradient id="back" cx="0" cy="0" r="${RFIG}" gradientUnits="userSpaceOnUse">
    <stop offset="0.55" stop-color="${light}" stop-opacity="0"/><stop offset="0.62" stop-color="${light}" stop-opacity="0.65"/><stop offset="0.85" stop-color="${light}"/><stop offset="1" stop-color="${light}" stop-opacity="0.35"/>
  </radialGradient>
  <filter id="glow" x="-100%" y="-100%" width="300%" height="300%"><feGaussianBlur stdDeviation="7"/></filter>
  <filter id="keyline" x="-10%" y="-10%" width="120%" height="120%"><feMorphology operator="dilate" radius="6"/><feGaussianBlur stdDeviation="3"/></filter>
  <radialGradient id="lampOff" cx="0.4" cy="0.35" r="0.7"><stop offset="0" stop-color="#26262A"/><stop offset="1" stop-color="#09090B"/></radialGradient>
  <linearGradient id="arcLit" gradientUnits="userSpaceOnUse" x1="${OX - RARC}" y1="0" x2="${OX + RARC}" y2="0"><stop offset="0" stop-color="#7FD8FF"/><stop offset="1" stop-color="#E8F7FF"/></linearGradient>
  <radialGradient id="ringMetal" cx="0.4" cy="0.3" r="0.8"><stop offset="0" stop-color="#2A2A2F"/><stop offset="1" stop-color="#0D0D10"/></radialGradient>
</defs>
<rect width="3840" height="2160" fill="#000"/>
<g transform="translate(${OX},${OY})">${copies}${seams}</g>
<circle cx="${OX}" cy="${OY}" r="${RCORE}" fill="#000"/>
<circle cx="${OX}" cy="${OY}" r="${RCORE}" fill="none" stroke="#1E1E22" stroke-width="2"/>
<circle cx="${OX}" cy="${OY}" r="215" fill="none" stroke="url(#ringMetal)" stroke-width="10"/>
${knurl}
<circle cx="${OX}" cy="${OY}" r="210" fill="none" stroke="#4A4A52" stroke-width="1" opacity="0.7"/>
${arc}
${lamps}
<text x="${AX}" y="${AY - 10}" font-family="Exo 2" font-weight="800" font-size="186" fill="#F4F2EE" text-anchor="middle">${gearTxt}</text>
<text x="${AX}" y="${AY + 60}" font-family="Exo 2" font-weight="400" font-size="74" fill="#F4F4F6" text-anchor="middle" style="font-variant-numeric:tabular-nums">${s.speed}</text>
<text x="${AX}" y="${AY + 236}" font-family="Exo 2" font-weight="600" font-size="42" fill="#000" filter="url(#keyline)" text-anchor="middle">${gF} g</text>
<text x="${AX}" y="${AY + 236}" font-family="Exo 2" font-weight="600" font-size="42" fill="#F0EEE8" text-anchor="middle">${gF}<tspan font-size="28" fill="#767A82"> g</tspan></text>
<text x="${AX + 430}" y="${AY + 180}" font-family="Barlow Semi Condensed" font-weight="600" font-size="28" fill="#767A82" text-anchor="middle" letter-spacing="3">PORSCHE</text>
</svg>`;
  const file = join(OUT, `km_${s.name}.svg`);
  writeFileSync(file, svg);
  return file;
}

const base = { shiftRpm: 7600, maxRpm: 8500, glat: 0, glong: 0, thr: 0.3, limiter: false, strobeOn: false };
const states = [
  { name: '01_g1_cruise', gear: 1, rpm: 2400, speed: 24, thr: 0.2 },
  { name: '02_g2_pull', gear: 2, rpm: 5600, speed: 71, thr: 1.0, glong: 0.6 },
  { name: '03_g3_lateral', gear: 3, rpm: 4800, speed: 96, thr: 0.5, glat: 0.8 },
  { name: '04_g6_fan', gear: 6, rpm: 5200, speed: 188, thr: 0.5, glat: 1.0, t: 0.35 },
  { name: '05_g6_still', gear: 6, rpm: 4400, speed: 160, thr: 0.3 },
  { name: '06_g4_braking', gear: 4, rpm: 3800, speed: 122, thr: 0.0, glong: -1.1 },
  { name: '07_g6_limiter', gear: 6, rpm: 7900, speed: 232, thr: 1.0, limiter: true, strobeOn: true, glong: 0.3 },
  { name: '08_g10_still', gear: 10, rpm: 5000, speed: 301, thr: 0.4 },
];
for (const st of states) console.log(board({ ...base, ...st }));
