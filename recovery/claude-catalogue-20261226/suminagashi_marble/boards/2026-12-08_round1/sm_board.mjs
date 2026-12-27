// SuminagashiMarble board round 1 (orch-abstract, 2026-12-08). Scratch generator, not repo code.
// Writes one 3840x2160 SVG per state; visual-review render-svg draws them to PNG.
// Layout: RESEARCH.md "Layout that is not the shared skeleton" (source at C = (-300, 0), R0 = 130).
import { writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const OUT = dirname(fileURLToPath(import.meta.url));
const AX = 1920, AY = 1835;            // cockpit anchor
const CX = -300, CY = 0;               // source (local)
const R0 = 130;                        // ink source radius (lamp lip)
const A = 8100;                        // 90^2: every ring's area / pi
const CLEAR = 0.6;                    // share of each ring's area that is the clear-water drop (B1)
const ZCAP = 57;                       // comb cap: z = ZCAP * tanh(60 g / ZCAP) (RESEARCH open q. 4 estimate)
const C_STROKE = 90;                   // tine falloff c
const W = { x0: -578, x1: 578, y0: -170, y1: 170, r: 90 };   // water, corner radius for the scrim fit
const SHIFT = '#FF5A1F';
const N = 192;                         // points per edge

// Ink ramp by ring age (gear number 1..10): sumi -> indigo -> beni (RESEARCH §9 item 9).
const STOPS = [[1, [200, 197, 190]], [5, [88, 116, 214]], [10, [214, 92, 140]]];
function inkOf(g) {
  for (let i = 0; i < STOPS.length - 1; i++) {
    const [ga, ca] = STOPS[i], [gb, cb] = STOPS[i + 1];
    if (g <= gb) {
      const t = (g - ga) / (gb - ga);
      return ca.map((v, k) => Math.round(v + (cb[k] - v) * t));
    }
  }
  return STOPS[STOPS.length - 1][1];
}
const rgb = (c) => `rgb(${c[0]},${c[1]},${c[2]})`;

const comb = (g) => ZCAP * Math.tanh((60 * g) / ZCAP);

// Forward map of a point at local (x, y): lateral stroke (horizontal line through C, moves along x),
// then longitudinal stroke (vertical line through C, moves along y; braking = forward = up).
function strokes(x, y, glat, glong) {
  const zl = comb(glat);
  x += zl * Math.pow(2, -Math.abs(y - CY) / C_STROKE);
  const zg = comb(-glong); // braking (glong < 0) drags the ink forward (up, -y)
  y -= zg * Math.pow(2, -Math.abs(x - CX) / C_STROKE);
  return [x, y];
}

// A closed edge at radius rho round C, combed; inserts the stroke-line crossings (RESEARCH §4.3).
// The hand's wobble (RESEARCH §9 item 2): 2 to 4 lobes, at most 2.5 px, fixed per ring (per car in the build).
function wob(gk, a) {
  const k1 = 2 + (gk % 3), k2 = 3 + ((gk * 7) % 4);
  return 1.6 * Math.sin(k1 * a + gk * 1.7) + 0.9 * Math.sin(k2 * a + gk * 0.6);
}
function edge(rho, glat, glong, gk = 0) {
  const pts = [];
  const angs = [];
  for (let i = 0; i < N; i++) angs.push((i / N) * Math.PI * 2);
  angs.push(0, Math.PI / 2, Math.PI, (3 * Math.PI) / 2);
  angs.sort((a, b) => a - b);
  let last = -1;
  for (const a of angs) {
    if (Math.abs(a - last) < 1e-9) continue;
    last = a;
    const [x, y] = strokes(CX + (rho + wob(gk, a)) * Math.cos(a), CY + (rho + wob(gk, a)) * Math.sin(a), glat, glong);
    pts.push([AX + x, AY + y]);
  }
  return 'M' + pts.map((p) => p[0].toFixed(2) + ',' + p[1].toFixed(2)).join('L') + 'Z';
}

function roundRect(x0, y0, x1, y1, r) {
  return `M${x0 + r},${y0}H${x1 - r}A${r},${r} 0 0 1 ${x1},${y0 + r}V${y1 - r}A${r},${r} 0 0 1 ${x1 - r},${y1}H${x0 + r}A${r},${r} 0 0 1 ${x0},${y1 - r}V${y0 + r}A${r},${r} 0 0 1 ${x0 + r},${y0}Z`;
}

function board(s) {
  const { name, gear, f, rpm, shiftRpm, maxRpm, speed, glat, glong, thr, limiter, strobeOn } = s;
  // Rings: newest (gear n) innermost; ring of age j (gear n - j) spans area index [j + 0, j + 1) after
  // the growing drop f: inner^2 = R0^2 + (f_newest_part) ...
  // Areas outward from the lip: newest ring holds f, every older ring holds 1.
  const rings = [];
  let acc = 0;
  for (let gk = gear; gk >= 1; gk--) {
    const share = gk === gear ? f : 1;
    if (share <= 0.002) { continue; }
    const inner = Math.sqrt(R0 * R0 + acc * A);
    const outer = Math.sqrt(R0 * R0 + (acc + share) * A);
    // the clear drop sits on the inner side of each ring (the next, newer drop pushed it out)
    const inkInner = Math.sqrt(R0 * R0 + (acc + share * CLEAR) * A);
    rings.push({ gk, inner, outer, inkInner, newest: gk === gear });
    acc += share;
  }
  const waterPath = roundRect(AX + W.x0, AY + W.y0, AX + W.x1, AY + W.y1, W.r);
  let ink = '';
  // Draw from the outermost ring in, each ink band as (outer filled) minus (inkInner) using evenodd.
  for (const r of [...rings].reverse()) {
    let col = inkOf(r.gk);
    let op = Math.max(0.3, 0.66 - 0.05 * (gear - r.gk));
    if (r.newest) {
      op = 0.55 + 0.4 * thr;
      if (limiter) { col = [255, 90, 31]; op = 0.9; }
    }
    ink += `<path d="${edge(r.outer, glat, glong, r.gk)} ${edge(r.inkInner, glat, glong, r.gk)}" fill-rule="evenodd" fill="${rgb(col)}" fill-opacity="${op.toFixed(2)}"/>`;
  }

  // Lamps: 10 on the collar r 118 round C, 165 deg .. 15 deg over the top; fill outside-in by pairs.
  const lampR = 118;
  const frac = Math.max(0, Math.min(1, (rpm - shiftRpm * 0.8) / (shiftRpm * 0.2)));
  const pairsLit = limiter ? 5 : Math.floor(frac * 5 + 1e-6);
  const pairCol = ['#E9C985', '#E9C985', '#F2B061', '#FF8A3D', SHIFT];
  let lamps = '';
  for (let i = 0; i < 10; i++) {
    const deg = 165 - i * (150 / 9);
    const a = (deg * Math.PI) / 180;
    const x = AX + CX + lampR * Math.cos(a), y = AY + CY - lampR * Math.sin(a);
    const pair = Math.min(i, 9 - i); // 0 outermost .. 4 centre
    const lit = limiter ? strobeOn : pair < pairsLit;
    const col = limiter ? SHIFT : pairCol[pair];
    if (lit) {
      lamps += `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="16" fill="${col}" opacity="0.28" filter="url(#glow)"/>`;
      lamps += `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="10" fill="url(#lampOn${limiter ? 'S' : pair})"/>`;
    } else {
      lamps += `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="10" fill="url(#lampOff)" stroke="#2A2620" stroke-width="1.2"/>`;
      lamps += `<circle cx="${(x - 3).toFixed(1)}" cy="${(y - 4).toFixed(1)}" r="2.6" fill="#5A5248" opacity="0.8"/>`;
    }
  }

  // Rim light bar along the lower lip, x -540..540 at y +192, lit from the left to rpm/max.
  const bx0 = AX - 540, bx1 = AX + 540, by = AY + 192;
  const litX = bx0 + (bx1 - bx0) * Math.min(1, rpm / maxRpm);
  const shiftX = bx0 + (bx1 - bx0) * (shiftRpm / maxRpm);
  let bar = `<rect x="${bx0}" y="${by - 3}" width="${bx1 - bx0}" height="6" rx="3" fill="#1A1714"/>`;
  bar += `<rect x="${bx0}" y="${by - 3}" width="${(litX - bx0).toFixed(1)}" height="6" rx="3" fill="url(#barLit)"/>`;
  bar += `<rect x="${shiftX.toFixed(1)}" y="${by - 9}" width="3" height="18" fill="${SHIFT}" opacity="0.85"/>`;
  for (let k = 0; k <= Math.floor(maxRpm / 1000); k++) {
    const x = bx0 + (bx1 - bx0) * ((k * 1000) / maxRpm);
    bar += `<rect x="${(x - 1).toFixed(1)}" y="${by + 8}" width="2" height="8" fill="#767A82"/>`;
    bar += `<text x="${x.toFixed(1)}" y="${AY + 240}" font-family="Barlow Semi Condensed" font-weight="500" font-size="34" fill="#767A82" text-anchor="middle">${k}</text>`;
  }

  const gx = AX + CX, gy = AY + CY;
  const forceTxt = Math.hypot(glat, glong).toFixed(1);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">
<defs>
  <filter id="soft" x="-5%" y="-5%" width="110%" height="110%"><feGaussianBlur stdDeviation="1.6"/></filter>
  <filter id="glow" x="-100%" y="-100%" width="300%" height="300%"><feGaussianBlur stdDeviation="7"/></filter>
  <filter id="keyline" x="-10%" y="-10%" width="120%" height="120%"><feMorphology operator="dilate" radius="7"/><feGaussianBlur stdDeviation="3"/></filter>
  <clipPath id="waterClip"><path d="${waterPath}"/></clipPath>
  <linearGradient id="lip" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#2B201B"/><stop offset="0.35" stop-color="#140E0C"/><stop offset="1" stop-color="#070505"/>
  </linearGradient>
  <linearGradient id="lipSheen" x1="0" y1="0" x2="1" y2="0">
    <stop offset="0" stop-color="#6A5446" stop-opacity="0.55"/><stop offset="0.35" stop-color="#3A2C24" stop-opacity="0.2"/><stop offset="1" stop-color="#000" stop-opacity="0"/>
  </linearGradient>
  <radialGradient id="water" cx="0.3" cy="0.15" r="0.9">
    <stop offset="0" stop-color="#0B0C0E"/><stop offset="1" stop-color="#030304"/>
  </radialGradient>
  <radialGradient id="stone" cx="0.38" cy="0.3" r="0.75">
    <stop offset="0" stop-color="#2E2E31"/><stop offset="0.45" stop-color="#141416"/><stop offset="1" stop-color="#050506"/>
  </radialGradient>
  <radialGradient id="stoneSpec" cx="0.34" cy="0.26" r="0.22">
    <stop offset="0" stop-color="#9A9AA0" stop-opacity="0.35"/><stop offset="1" stop-color="#9A9AA0" stop-opacity="0"/>
  </radialGradient>
  <radialGradient id="lampOff" cx="0.4" cy="0.35" r="0.7"><stop offset="0" stop-color="#2A2520"/><stop offset="1" stop-color="#0B0907"/></radialGradient>
  ${pairCol.map((c, i) => `<radialGradient id="lampOn${i}" cx="0.4" cy="0.35" r="0.7"><stop offset="0" stop-color="#FFF6E6"/><stop offset="0.45" stop-color="${c}"/><stop offset="1" stop-color="${c}" stop-opacity="0.85"/></radialGradient>`).join('')}
  <radialGradient id="lampOnS" cx="0.4" cy="0.35" r="0.7"><stop offset="0" stop-color="#FFE2D2"/><stop offset="0.45" stop-color="${SHIFT}"/><stop offset="1" stop-color="${SHIFT}"/></radialGradient>
  <linearGradient id="barLit" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#E9C985"/><stop offset="1" stop-color="#FFF1D6"/></linearGradient>
</defs>
<rect width="3840" height="2160" fill="#000"/>
<!-- urushi lip (10 px) and water -->
<path d="${roundRect(AX + W.x0 - 10, AY + W.y0 - 10, AX + W.x1 + 10, AY + W.y1 + 10, W.r + 10)}" fill="url(#lip)"/>
<path d="${roundRect(AX + W.x0 - 10, AY + W.y0 - 10, AX + W.x1 + 10, AY + W.y1 + 10, W.r + 10)}" fill="url(#lipSheen)"/>
<path d="${waterPath}" fill="url(#water)"/>
<g clip-path="url(#waterClip)"><g filter="url(#soft)">${ink}</g></g>
<!-- gear stone (river pebble, still) -->
<circle cx="${gx}" cy="${gy + 6}" r="104" fill="#000" opacity="0.9" filter="url(#glow)"/>
<circle cx="${gx}" cy="${gy}" r="100" fill="url(#stone)"/>
<circle cx="${gx}" cy="${gy}" r="100" fill="url(#stoneSpec)"/>
<circle cx="${gx}" cy="${gy}" r="99" fill="none" stroke="#3A3A3E" stroke-width="1.5" opacity="0.6"/>
${lamps}
<text x="${gx}" y="${gy + 80}" font-family="Exo 2" font-weight="800" font-size="226" fill="#F4F2EE" text-anchor="middle">${gear}</text>
<!-- speed and felt force on open water downstream, with a black keyline -->
<g font-family="Exo 2" text-anchor="middle">
  <text x="${AX + 300}" y="${AY + 15}" font-weight="300" font-size="128" fill="#000" filter="url(#keyline)" style="font-variant-numeric:tabular-nums">${speed}</text>
  <text x="${AX + 300}" y="${AY + 15}" font-weight="300" font-size="128" fill="#ECEAE6" style="font-variant-numeric:tabular-nums">${speed}</text>
  <text x="${AX + 300}" y="${AY + 66}" font-family="Barlow Semi Condensed" font-weight="600" font-size="34" fill="#000" filter="url(#keyline)">km/h</text>
  <text x="${AX + 300}" y="${AY + 66}" font-family="Barlow Semi Condensed" font-weight="600" font-size="34" fill="#767A82" letter-spacing="2">km/h</text>
  <text x="${AX + 300}" y="${AY + 133}" font-weight="500" font-size="60" fill="#000" filter="url(#keyline)">${forceTxt} g</text>
  <text x="${AX + 300}" y="${AY + 133}" font-weight="500" font-size="60" fill="#ECE8E0" style="font-variant-numeric:tabular-nums">${forceTxt}<tspan font-size="36" fill="#767A82"> g</tspan></text>
</g>
${bar}
<!-- logo zone on the upper lip, right end -->
<text x="${AX + 470}" y="${AY - 196}" font-family="Barlow Semi Condensed" font-weight="600" font-size="30" fill="#767A82" text-anchor="middle" letter-spacing="3">PORSCHE</text>
</svg>`;
  const file = join(OUT, `sm_${name}.svg`);
  writeFileSync(file, svg);
  return file;
}

const base = { shiftRpm: 7600, maxRpm: 8500, glat: 0, glong: 0, thr: 0.3, limiter: false, strobeOn: false };
const states = [
  { name: '01_idle', gear: 1, f: 0.04, rpm: 950, speed: 0, thr: 0.0 },
  { name: '02_g1_pull', gear: 1, f: 0.72, rpm: 6000, speed: 48, thr: 1.0, glong: 0.6 },
  { name: '03_g4_cruise', gear: 4, f: 0.35, rpm: 3900, speed: 112, thr: 0.25 },
  { name: '04_g4_lateral', gear: 4, f: 0.55, rpm: 4900, speed: 131, thr: 0.6, glat: 0.9 },
  { name: '05_g8_still', gear: 8, f: 0.5, rpm: 5200, speed: 284, thr: 0.4 },
  { name: '06_g8_braking', gear: 8, f: 0.3, rpm: 4300, speed: 241, thr: 0.0, glong: -1.1, glat: 0.35 },
  { name: '07_g6_limiter', gear: 6, f: 1.0, rpm: 7900, speed: 238, thr: 1.0, limiter: true, strobeOn: true, glong: 0.3 },
];
for (const s of states) console.log(board({ ...base, ...s }));
