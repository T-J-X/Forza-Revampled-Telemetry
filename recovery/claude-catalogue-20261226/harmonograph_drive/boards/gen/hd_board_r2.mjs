// HarmonographDrive board r2 generator (scratch tool on the FH6 drive, not a repo file).
// Usage: node hd_board_r2.mjs <outdir>
// Writes one 3840x2160 HTML per state (dash at its true cockpit anchor (1920,1835)), plus levels.json.
// r2 answers the r1 review (D:\FH6\dashes\harmonograph_drive\boards\r1_review_orch-reviewers\FINDINGS.md).
import { writeFileSync, mkdirSync } from 'node:fs';
const OUT = process.argv[2];
mkdirSync(OUT, { recursive: true });
const FONTS = 'file:///C:/Users/Terry/Documents/FOV%20and%20Dash%20digtal%20clusters/assets/fonts/';
const f2 = (n) => (+n).toFixed(2);
const AX = 1920, AY = 1835; // cockpit anchor
const X = (x) => AX + x, Y = (y) => AY + y;

// ---------- relative luminance (WCAG, sRGB) ----------
function lum(hex) {
  const c = hex.replace('#', '');
  const v = [0, 2, 4].map((i) => parseInt(c.slice(i, i + 2), 16) / 255).map((u) => (u <= 0.04045 ? u / 12.92 : ((u + 0.055) / 1.055) ** 2.4));
  return 0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2];
}
const contrast = (a, b) => { const la = lum(a), lb = lum(b); return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05); };

// ---------- levels: every static part at or under 0.20 (r1 finding "Static: no") ----------
const STATIC = {
  brassHi: '#8a7246',    // brass highlight (rail, rims): the brightest static pixel
  brassMid: '#5e4c2c',
  brassLo: '#2c2312',
  steelLip: '#3e434a',   // U-channel lips
  steelFloor: '#15181c', // U-channel floor (unlit arc base)
  tick: '#5a5f66',
  scaleNum: '#6c7178',   // scale numerals (r1: 0.444, now under 0.20)
  printRed: '#5a1d16',   // printed red zone and limiter mark
  lampOff: '#2a1f0e',    // unlit lamp ring inside each bob
  plaqueText: '#70757c', // wordmark on the rail plaque
  unitText: '#70757c',   // MPH
  cardEdge: '#2b3138',
  cardFace: '#07090c',
  bobFace: '#08090b',
};
const LIVE = {
  gear: '#f2f4f6', speed: '#eef1f4', caption: '#a7b1bb',
  ink: '#a9d8ff', inkDeep: '#5aa6ee', fill: '#7cc0ff', shift: '#ffb43c', shiftCore: '#ffe2a8',
  red: '#ff3a24', redCore: '#ffd2c4', redDim: '#c42a1a',
};
for (const [k, v] of Object.entries(STATIC)) if (lum(v) > 0.2) throw new Error(`static ${k} ${v} is ${lum(v)}`);

// ---------- car and scale (default preview car 3667, 2021 911 GT3) ----------
const CAR = { brand: 'PORSCHE', maxRpm: 9500, shiftRpm: 8600, limiterRpm: 9000 };
const frac = (rpm) => Math.max(0, Math.min(1, rpm / CAR.maxRpm));

// ---------- geometry (local px round the anchor) ----------
const G = {
  railY: -290, railX: 650,
  head: { x: 470, y: 10, r: 130 }, // gear head at -x, speed head at +x
  arc: { r: 172, w: 20, a0: 105, sweep: 150, num: 204 },
  card: { x0: -222, x1: 222, y0: -150, y1: 140, rx: 7 },
  fig: { cx: 0, cy: -18, R: 116 },
  envelope: { x0: -720, y0: -320, x1: 720, y1: 240 },
};
const deg = Math.PI / 180;
// left arc runs 105deg -> 255deg (outer side of the gear head, bottom to top); right arc mirrors (75 -> -75).
const arcAng = (side, f) => (side < 0 ? G.arc.a0 + f * G.arc.sweep : 180 - G.arc.a0 - f * G.arc.sweep);
const arcPt = (side, f, r) => { const a = arcAng(side, f) * deg; return [X(side * G.head.x + r * Math.cos(a)), Y(G.head.y + r * Math.sin(a))]; };
function arcPath(side, f0, f1, r) {
  if (f1 <= f0) return '';
  const [sx, sy] = arcPt(side, f0, r), [ex, ey] = arcPt(side, f1, r);
  const large = (f1 - f0) * G.arc.sweep > 180 ? 1 : 0;
  const sweep = side < 0 ? 1 : 0;
  return `M${f2(sx)} ${f2(sy)} A${r} ${r} 0 ${large} ${sweep} ${f2(ex)} ${f2(ey)}`;
}

// ---------- the rotary harmonograph (RESEARCH 4.1, 4.3, 4.5) ----------
// z(t) = A1 e^(-d t) e^(i t) + A2 e^(-d t) e^(-i(k t + phi)), 24 base turns, e^(-dT) from throttle.
function figure({ k, phi = 0, decay = 1.5, turns = 24, n = 4096, coRotating = false }) {
  const T = turns * 2 * Math.PI, d = decay / T;
  const A1 = G.fig.R * 0.7, A2 = G.fig.R * 0.3;
  const pts = [];
  for (let i = 0; i < n; i++) {
    const t = (i / (n - 1)) * T, e = Math.exp(-d * t);
    const s2 = coRotating ? 1 : -1;
    const x = A1 * e * Math.cos(t) + A2 * e * Math.cos(s2 * (k * t + phi));
    const y = A1 * e * Math.sin(t) + A2 * e * Math.sin(s2 * (k * t + phi));
    pts.push([x, y]);
  }
  return pts;
}
// Length-wise ink fade: the freshest ink (outer turns) at full, the last turns (centre) at `tail`.
function strokeFigure(pts, { color, deep, master = 1, tail = 0.18, width = 1.6, rot = 0, chunks = 96 }) {
  const c = Math.cos(rot), s = Math.sin(rot);
  const P = pts.map(([x, y]) => [X(G.fig.cx + x * c - y * s), Y(G.fig.cy + x * s + y * c)]);
  let out = '';
  const per = Math.ceil(P.length / chunks);
  for (let j = 0; j < chunks; j++) {
    const a = j * per, b = Math.min(P.length - 1, (j + 1) * per);
    if (b <= a) break;
    const u = j / (chunks - 1);
    const alpha = master * (1 - (1 - tail) * u ** 0.8);
    const col = u < 0.55 ? color : deep;
    let d = `M${f2(P[a][0])} ${f2(P[a][1])}`;
    for (let i = a + 1; i <= b; i++) d += `L${f2(P[i][0])} ${f2(P[i][1])}`;
    out += `<path d="${d}" stroke="${col}" stroke-opacity="${alpha.toFixed(3)}" stroke-width="${width}" fill="none" stroke-linejoin="round" stroke-linecap="round"/>`;
  }
  return out;
}

// ---------- states ----------
// rpm: live rpm; gear; speed mph; k: the gear's learned figure ratio r_gear/3.0 (GR86 table, RESEARCH 4.5);
// slip: tyre slip (precession), stage: rest|build|shift|limOn|limOff; pen: 'down'|'lifted'
const STATES = [
  { id: 's01_idle', title: '01 Idle (N, parked)', rpm: 850, gear: 'N', mph: 0, k: 1.658, phi: 0.0, pen: 'lifted', stage: 'rest', cap: ['N', 'PEN LIFTED'], decay: 1.5, master: 0.35 },
  { id: 's02_cruise', title: '02 Mid cruise (4th, grip)', rpm: 4800, gear: '4', mph: 72, k: 1.658, phi: 0.0, pen: 'down', stage: 'rest', cap: ['4 · 1 : 1.66', 'GRIP'], decay: 1.5, master: 0.62 },
  { id: 's03a_shift', title: '03a At shift, under limiter (3rd)', rpm: 8650, gear: '3', mph: 101, k: 2.106, phi: 0.6, pen: 'down', stage: 'shift', cap: ['3 · 1 : 2.11', 'SHIFT'], decay: 1.15, master: 0.9 },
  { id: 's03b_limiter_on', title: '03b Limiter, strobe on-phase', rpm: 9000, gear: '3', mph: 105, k: 2.106, phi: 0.6, pen: 'down', stage: 'limOn', cap: ['3 · 1 : 2.11', 'LIMITER'], decay: 1.15, master: 0.9 },
  { id: 's03c_limiter_off', title: '03c Limiter, strobe off-phase', rpm: 9000, gear: '3', mph: 105, k: 2.106, phi: 0.6, pen: 'down', stage: 'limOff', cap: ['3 · 1 : 2.11', 'LIMITER'], decay: 1.15, master: 0.9 },
  { id: 's04_drift', title: '04 Drift / wheelspin (2nd, +14% slip)', rpm: 6200, gear: '2', mph: 47, k: 2.992, phi: 1.9, pen: 'down', stage: 'rest', cap: ['2 · 1 : 2.99', 'SLIP +14%'], decay: 1.2, master: 0.7, smear: true },
  { id: 's05_first', title: '05 First gear (high k), build-up', rpm: 7400, gear: '1', mph: 33, k: 4.956, phi: 0.3, pen: 'down', stage: 'build', cap: ['1 · 1 : 4.96', 'GRIP'], decay: 1.5, master: 0.62 },
];

function defs() {
  return `<defs>
  <linearGradient id="brassRod" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${STATIC.brassHi}"/><stop offset="0.45" stop-color="${STATIC.brassMid}"/><stop offset="1" stop-color="${STATIC.brassLo}"/></linearGradient>
  <linearGradient id="brassRodV" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="${STATIC.brassLo}"/><stop offset="0.4" stop-color="${STATIC.brassHi}"/><stop offset="1" stop-color="${STATIC.brassLo}"/></linearGradient>
  <radialGradient id="brassRim" cx="0.38" cy="0.3" r="0.8"><stop offset="0" stop-color="${STATIC.brassHi}"/><stop offset="0.55" stop-color="${STATIC.brassMid}"/><stop offset="1" stop-color="${STATIC.brassLo}"/></radialGradient>
  <radialGradient id="bobFace" cx="0.45" cy="0.35" r="0.75"><stop offset="0" stop-color="#0d0f12"/><stop offset="1" stop-color="${STATIC.bobFace}"/></radialGradient>
  <linearGradient id="cardGlass" x1="0" y1="0" x2="0.3" y2="1"><stop offset="0" stop-color="#0b0e12"/><stop offset="0.6" stop-color="${STATIC.cardFace}"/><stop offset="1" stop-color="#050608"/></linearGradient>
  <filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="9"/></filter>
  <filter id="glowS" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="3"/></filter>
  <filter id="soot" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="2" seed="7"/><feColorMatrix values="0 0 0 0 0.05  0 0 0 0 0.055  0 0 0 0 0.065  0 0 0 0.35 0"/><feComposite in2="SourceGraphic" operator="in"/></filter>
</defs>`;
}

function rail() {
  const y = Y(G.railY), x0 = X(-G.railX), x1 = X(G.railX);
  let s = '';
  // end brackets clamp the rail to the binnacle top (they leave the envelope upward only to y -320)
  for (const sx of [-1, 1]) {
    const bx = X(sx * G.railX);
    s += `<rect x="${bx - 7}" y="${Y(-320)}" width="14" height="${G.railY + 320 + 4}" fill="url(#brassRodV)"/>`;
    s += `<rect x="${bx - 13}" y="${y - 9}" width="26" height="18" rx="3" fill="url(#brassRod)" stroke="${STATIC.brassLo}" stroke-width="1"/>`;
    s += `<circle cx="${bx}" cy="${y}" r="2.5" fill="${STATIC.brassLo}"/>`;
  }
  s += `<rect x="${x0}" y="${y - 5}" width="${x1 - x0}" height="10" rx="5" fill="url(#brassRod)"/>`;
  s += `<line x1="${x0 + 6}" y1="${y - 3}" x2="${x1 - 6}" y2="${y - 3}" stroke="${STATIC.brassHi}" stroke-width="1" stroke-opacity="0.6"/>`;
  // wordmark plaque riveted to the rail centre, above the card's gimbal
  s += `<rect x="${X(-74)}" y="${Y(-318)}" width="148" height="22" rx="3" fill="#0b0c0e" stroke="${STATIC.brassMid}" stroke-width="1.5"/>`;
  s += `<circle cx="${X(-66)}" cy="${Y(-307)}" r="2" fill="${STATIC.brassMid}"/><circle cx="${X(66)}" cy="${Y(-307)}" r="2" fill="${STATIC.brassMid}"/>`;
  s += `<text x="${X(0)}" y="${Y(-302)}" font-family="Michroma" font-size="12" letter-spacing="3" fill="${STATIC.plaqueText}" text-anchor="middle">${CAR.brand}</text>`;
  return s;
}

function knuckle(x) {
  // pivot knuckle: a brass yoke round the rail with a pin
  return `<rect x="${X(x) - 11}" y="${Y(G.railY) - 9}" width="22" height="22" rx="4" fill="url(#brassRim)" stroke="${STATIC.brassLo}"/>` +
    `<circle cx="${X(x)}" cy="${Y(G.railY) + 2}" r="3.5" fill="${STATIC.brassLo}"/>`;
}

function card(st) {
  const c = G.card;
  let s = '';
  // the drawing table hangs from the rail on its own gimbal pendulum: pivot, rod, yoke, two lugs
  s += knuckle(0);
  s += `<rect x="${X(-3)}" y="${Y(G.railY + 10)}" width="6" height="${-172 - (G.railY + 10)}" fill="url(#brassRodV)"/>`;
  s += `<rect x="${X(-160)}" y="${Y(-176)}" width="320" height="8" rx="4" fill="url(#brassRod)"/>`;
  s += `<circle cx="${X(0)}" cy="${Y(-172)}" r="7" fill="url(#brassRim)" stroke="${STATIC.brassLo}"/>`;
  for (const sx of [-1, 1]) s += `<rect x="${X(sx * 150) - 4}" y="${Y(-172)}" width="8" height="26" rx="2" fill="url(#brassRodV)"/><circle cx="${X(sx * 150)}" cy="${Y(-153)}" r="3" fill="${STATIC.brassLo}"/>`;
  // smoked-glass card (ComfyUI soot plate goes here at stage 3)
  s += `<rect x="${X(c.x0)}" y="${Y(c.y0)}" width="${c.x1 - c.x0}" height="${c.y1 - c.y0}" rx="${c.rx}" fill="url(#cardGlass)" stroke="${STATIC.cardEdge}" stroke-width="1.5"/>`;
  s += `<rect x="${X(c.x0)}" y="${Y(c.y0)}" width="${c.x1 - c.x0}" height="${c.y1 - c.y0}" rx="${c.rx}" fill="#000" filter="url(#soot)"/>`;
  s += `<line x1="${X(c.x0 + 8)}" y1="${Y(c.y0) + 2}" x2="${X(c.x1 - 8)}" y2="${Y(c.y0) + 2}" stroke="#3a414a" stroke-width="1" stroke-opacity="0.7"/>`;
  // the figure
  const inkCol = st.stage === 'shift' || st.stage === 'limOn' || st.stage === 'limOff' ? LIVE.shift : LIVE.ink;
  const inkDeep = st.stage === 'shift' || st.stage === 'limOn' || st.stage === 'limOff' ? '#d98a1e' : LIVE.inkDeep;
  const pts = figure({ k: st.k, phi: st.phi, decay: st.decay });
  if (st.smear) {
    // precession under +14% slip: 1.4 lobes/s; clutch-free wheelspin shows as the turn itself,
    // the board marks it with a 6-ghost trail (the last 60 ms) behind the turning figure
    const lobe = (2 * Math.PI) / (1 + st.k), dRot = 1.4 * lobe * 0.06;
    for (let j = 6; j >= 1; j--) s += strokeFigure(pts, { color: inkCol, deep: inkDeep, master: st.master * 0.16 * (1 - j / 7), rot: -dRot * (j / 6) });
  }
  s += strokeFigure(pts, { color: inkCol, deep: inkDeep, master: st.master });
  // pen nib at the end of the stroke (the centre), lifted = hollow ring
  const last = pts[pts.length - 1];
  const nx = X(G.fig.cx + last[0]), ny = Y(G.fig.cy + last[1]);
  s += st.pen === 'lifted'
    ? `<circle cx="${nx}" cy="${ny}" r="4" fill="none" stroke="${STATIC.tick}" stroke-width="1.2"/>`
    : `<circle cx="${nx}" cy="${ny}" r="2.2" fill="${inkDeep}" fill-opacity="0.6"/>`;
  // live caption, inside the card's lower band (4.5:1 or better on the card face)
  s += `<line x1="${X(c.x0 + 14)}" y1="${Y(c.y1 - 34)}" x2="${X(c.x1 - 14)}" y2="${Y(c.y1 - 34)}" stroke="${STATIC.cardEdge}" stroke-width="1"/>`;
  s += `<text x="${X(c.x0 + 16)}" y="${Y(c.y1 - 11)}" font-family="Barlow Semi Condensed" font-weight="500" font-size="21" letter-spacing="1.2" fill="${LIVE.caption}">${st.cap[0]}</text>`;
  const capR = st.stage === 'shift' || st.stage === 'limOn' || st.stage === 'limOff' ? LIVE.shift : LIVE.caption;
  s += `<text x="${X(c.x1 - 16)}" y="${Y(c.y1 - 11)}" font-family="Barlow Semi Condensed" font-weight="600" font-size="21" letter-spacing="2" fill="${capR}" text-anchor="end">${st.cap[1]}</text>`;
  return s;
}

// lamp ring inside each bob: rest = off, build = ramp, shift = steady full, limiter = 10 Hz strobe (on hot / off dim, never dark)
function lampLevel(st) {
  if (st.stage === 'build') return Math.min(0.6, ((st.rpm - 0.8 * CAR.shiftRpm) / (0.2 * CAR.shiftRpm)) * 0.6);
  if (st.stage === 'shift') return 1.0;
  if (st.stage === 'limOn') return 1.25;
  if (st.stage === 'limOff') return 0.4;
  return 0;
}

function head(side, st) {
  const hx = X(side * G.head.x), hy = Y(G.head.y), r = G.head.r;
  let s = knuckle(side * G.head.x);
  s += `<rect x="${hx - 3}" y="${Y(G.railY + 10)}" width="6" height="${G.head.y - r - (G.railY + 10) + 6}" fill="url(#brassRodV)"/>`;
  s += `<rect x="${hx - 9}" y="${hy - r - 10}" width="18" height="16" rx="3" fill="url(#brassRim)"/>`; // rod clamp on the bob
  s += `<circle cx="${hx}" cy="${hy}" r="${r}" fill="url(#brassRim)"/>`;
  s += `<circle cx="${hx}" cy="${hy}" r="${r - 4}" fill="none" stroke="${STATIC.brassLo}" stroke-width="2"/>`;
  s += `<circle cx="${hx}" cy="${hy}" r="${r - 13}" fill="url(#bobFace)"/>`;
  // the lamp ring sits under the bob's glass face
  const L = lampLevel(st);
  const strobe = st.stage === 'limOn' || st.stage === 'limOff';
  s += `<circle cx="${hx}" cy="${hy}" r="${r - 19}" fill="none" stroke="${STATIC.lampOff}" stroke-width="5"/>`;
  if (L > 0) {
    const col = LIVE.shift, core = LIVE.shiftCore;
    const a = Math.min(1, L);
    s += `<circle cx="${hx}" cy="${hy}" r="${r - 19}" fill="none" stroke="${col}" stroke-opacity="${(a * 0.75).toFixed(2)}" stroke-width="16" filter="url(#glow)"/>`;
    s += `<circle cx="${hx}" cy="${hy}" r="${r - 19}" fill="none" stroke="${col}" stroke-opacity="${a.toFixed(2)}" stroke-width="5"/>`;
    if (L >= 1) s += `<circle cx="${hx}" cy="${hy}" r="${r - 19}" fill="none" stroke="${core}" stroke-opacity="${(strobe && st.stage === 'limOn' ? 1 : 0.7).toFixed(2)}" stroke-width="2"/>`;
    // spill onto the brass rim (RL3: light in the lens, spilling on its housing)
    s += `<circle cx="${hx}" cy="${hy}" r="${r - 6}" fill="none" stroke="${col}" stroke-opacity="${(a * 0.22).toFixed(2)}" stroke-width="10" filter="url(#glowS)"/>`;
  }
  // glass dome highlight on the face (static, low)
  s += `<path d="M${hx - 70} ${hy - 72} A ${r - 20} ${r - 20} 0 0 1 ${hx + 40} ${hy - 98}" stroke="#2a2f36" stroke-width="3" fill="none" stroke-linecap="round"/>`;
  return s;
}

function arcs(st) {
  let s = '';
  const f = frac(st.rpm), fs = frac(CAR.shiftRpm), fl = frac(CAR.limiterRpm);
  for (const side of [-1, 1]) {
    // U-channel: floor + two lips (steel, static)
    s += `<path d="${arcPath(side, 0, 1, G.arc.r)}" stroke="${STATIC.steelLip}" stroke-width="${G.arc.w + 4}" fill="none" stroke-linecap="butt"/>`;
    s += `<path d="${arcPath(side, 0, 1, G.arc.r)}" stroke="${STATIC.steelFloor}" stroke-width="${G.arc.w - 2}" fill="none" stroke-linecap="butt"/>`;
    // printed red zone on the outer lip, shift_rpm -> limiter_rpm, and the limiter mark at limiter_rpm (RL15)
    const zoneLive = st.stage === 'shift' || st.stage === 'limOn' || st.stage === 'limOff';
    s += `<path d="${arcPath(side, fs, fl, G.arc.r + G.arc.w / 2 + 3)}" stroke="${zoneLive ? LIVE.red : STATIC.printRed}" stroke-width="4" fill="none"/>`;
    {
      const [a1, b1] = arcPt(side, fl, G.arc.r - G.arc.w / 2 - 2), [a2, b2] = arcPt(side, fl, G.arc.r + G.arc.w / 2 + 9);
      s += `<line x1="${f2(a1)}" y1="${f2(b1)}" x2="${f2(a2)}" y2="${f2(b2)}" stroke="${zoneLive ? LIVE.red : STATIC.printRed}" stroke-width="3"/>`;
    }
    // live fill: rpm, bottom to top; inside the red zone the fill turns live red (stage 3+ only)
    const fBlue = Math.min(f, fs);
    s += `<path d="${arcPath(side, 0, fBlue, G.arc.r)}" stroke="${LIVE.fill}" stroke-width="${G.arc.w - 8}" fill="none" stroke-linecap="butt"/>`;
    if (f > fs) {
      const hot = st.stage === 'limOn';
      s += `<path d="${arcPath(side, fs, f, G.arc.r)}" stroke="${hot ? LIVE.redCore : LIVE.red}" stroke-width="${G.arc.w - 8}" fill="none"/>`;
      s += `<path d="${arcPath(side, fs, f, G.arc.r)}" stroke="${LIVE.red}" stroke-opacity="${hot ? 0.8 : 0.45}" stroke-width="${G.arc.w + 6}" fill="none" filter="url(#glowS)"/>`;
    }
    // leading-edge bead of the fill (the reading point)
    if (f > 0.01) { const [bx, by] = arcPt(side, f, G.arc.r); s += `<circle cx="${f2(bx)}" cy="${f2(by)}" r="5" fill="${f > fs ? LIVE.redCore : '#d8ecff'}"/>`; }
    // ticks every 1,000 rpm, numerals 0 2 4 6 8 outboard (static, under 0.20)
    for (let rpm = 0; rpm <= CAR.maxRpm; rpm += 500) {
      const ff = frac(rpm), major = rpm % 1000 === 0;
      const [a1, b1] = arcPt(side, ff, G.arc.r + G.arc.w / 2 + 4), [a2, b2] = arcPt(side, ff, G.arc.r + G.arc.w / 2 + (major ? 13 : 8));
      s += `<line x1="${f2(a1)}" y1="${f2(b1)}" x2="${f2(a2)}" y2="${f2(b2)}" stroke="${STATIC.tick}" stroke-width="${major ? 2 : 1.2}"/>`;
      if (major && (rpm / 1000) % 2 === 0) {
        const [nx, ny] = arcPt(side, ff, G.arc.num + 8);
        s += `<text x="${f2(nx)}" y="${f2(ny + 8)}" font-family="Barlow Semi Condensed" font-weight="500" font-size="23" fill="${STATIC.scaleNum}" text-anchor="middle">${rpm / 1000}</text>`;
      }
    }
  }
  // the scale's unit, under the gear head (static print)
  s += `<text x="${X(0)}" y="${Y(G.card.y1 + 34)}" font-family="Barlow Semi Condensed" font-weight="500" font-size="16" letter-spacing="1.5" fill="${STATIC.scaleNum}" text-anchor="middle">× 1000 r/min</text>`;
  return s;
}

function readouts(st) {
  let s = '';
  const gx = X(-G.head.x), gy = Y(G.head.y);
  s += `<text x="${gx}" y="${gy + 84}" font-family="ExoTwo" font-weight="800" font-size="236" fill="${LIVE.gear}" text-anchor="middle">${st.gear}</text>`;
  const sx = X(G.head.x), sy = Y(G.head.y);
  s += `<text x="${sx}" y="${sy + 34}" font-family="ExoTwo" font-weight="300" font-size="132" fill="${LIVE.speed}" text-anchor="middle" font-variant-numeric="tabular-nums">${st.mph}</text>`;
  s += `<text x="${sx}" y="${sy + 78}" font-family="Michroma" font-size="17" letter-spacing="3" fill="${STATIC.unitText}" text-anchor="middle">MPH</text>`;
  return s;
}

function envelopeBox() {
  const e = G.envelope;
  return `<rect x="${X(e.x0)}" y="${Y(e.y0)}" width="${e.x1 - e.x0}" height="${e.y1 - e.y0}" fill="none" stroke="#ff00ff" stroke-width="2" stroke-dasharray="10 8"/>` +
    `<text x="${X(e.x0) + 6}" y="${Y(e.y1) - 8}" font-family="Barlow Semi Condensed" font-size="18" fill="#ff00ff">envelope 1440 x 560 from (1200,1515)</text>`;
}

function page(st, annotate) {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${defs()}<rect width="3840" height="2160" fill="#000"/>
${rail()}${arcs(st)}${head(-1, st)}${head(1, st)}${card(st)}${readouts(st)}${annotate ? envelopeBox() : ''}</svg>`;
  return `<!doctype html><html><head><meta charset="utf-8"><style>
@font-face{font-family:'ExoTwo';src:url('file:///D:/FH6/dashes/harmonograph_drive/boards/gen/fonts/Exo2-wght.ttf') format('truetype');font-weight:100 900}
@font-face{font-family:'Barlow Semi Condensed';src:url('${FONTS}barlow-semi-condensed/BarlowSemiCondensed-Medium.ttf');font-weight:500}
@font-face{font-family:'Barlow Semi Condensed';src:url('${FONTS}barlow-semi-condensed/BarlowSemiCondensed-SemiBold.ttf');font-weight:600}
@font-face{font-family:'Michroma';src:url('${FONTS}michroma/Michroma-Regular.ttf')}
html,body{margin:0;background:#000}svg{display:block}</style></head><body>${svg}</body></html>`;
}

for (const st of STATES) {
  writeFileSync(`${OUT}/${st.id}.html`, page(st, false));
  writeFileSync(`${OUT}/${st.id}_env.html`, page(st, true));
}
const levels = {
  static: Object.fromEntries(Object.entries(STATIC).map(([k, v]) => [k, { hex: v, lum: +lum(v).toFixed(4) }])),
  live: Object.fromEntries(Object.entries(LIVE).map(([k, v]) => [k, { hex: v, lum: +lum(v).toFixed(4) }])),
  captionOnCard: +contrast(LIVE.caption, STATIC.cardFace).toFixed(2),
  captionShiftOnCard: +contrast(LIVE.shift, STATIC.cardFace).toFixed(2),
  gearOnBobFace: +contrast(LIVE.gear, STATIC.bobFace).toFixed(2),
  speedOnBobFace: +contrast(LIVE.speed, STATIC.bobFace).toFixed(2),
  states: STATES.map((s) => ({ id: s.id, title: s.title, rpm: s.rpm, gear: s.gear, mph: s.mph, k: s.k, stage: s.stage, lamp: lampLevel(s) })),
  car: CAR, geometry: G,
};
writeFileSync(`${OUT}/levels.json`, JSON.stringify(levels, null, 2));
console.log(JSON.stringify({ captionOnCard: levels.captionOnCard, gear: levels.gearOnBobFace, maxStatic: Math.max(...Object.values(STATIC).map(lum)).toFixed(4) }));
