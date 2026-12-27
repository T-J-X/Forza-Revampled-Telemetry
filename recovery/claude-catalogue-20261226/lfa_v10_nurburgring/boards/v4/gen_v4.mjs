// LfaV10Nurburgring board v4 (2026-12-22): the real meter, measured. Board tooling on D:, not repo code.
// Writes one 3840x2160 SVG of the TFT per state; compose_v4.py puts the Blender ring over it.
// Lengths come from ref_13 (press photo, straight on) for the side gauges and AUTO, and ref_01 for SPORT.
import fs from 'node:fs';
import path from 'node:path';

const OUT = process.argv[2] || 'D:/FH6/dashes/lfa_v10_nurburgring/boards/v4/tft';
const CX = 1920, CY = 1795;          // dial centre: 40 px above the cockpit anchor (1920,1835)
const RO = 270, RI = 227;            // ring outer radius, glass edge
const RD = 155;                      // SPORT black disc
const RF = 227;                      // face outer edge (at the ring's lip)
const RN = 179;                      // SPORT numeral centre
const BT0 = 213, BT1 = 226;          // stage band / limiter arc track: the outermost 13 px of the face

// Review car (tools/preview-export states.rs): limiter 8700, idle 900.
const LIM = +(process.env.CAR || 8700), SHIFT = Math.round(0.97 * LIM);   // CAR=4500 draws another car's scale
const ST = [0.75, 0.85, 0.93].map(k => Math.round(k * SHIFT));
const LIM_ON = 0.985 * LIM;
// The scale law. 'marks' (proposed 2026-12-22): one mark of the ring, 30 degrees, is one step of 500, 1,000 or 2,000 rpm on
// every car; SPORT's top numeral stands two steps under the end and the knee four steps under the top, as on the real face.
// 'now' (v3.3): the end from the limiter, the top from the peak power, the knee at half the top; numbers leave the marks.
const LAW = process.env.LAW || 'marks', E11 = 1.1 * LIM, up = s => Math.ceil(E11 / s - 1e-6) * s;
const S = LAW === 'now' ? 1000 : up(1000) >= 8000 && up(1000) <= 15000 ? 1000 : up(1000) > 15000 ? 2000 : 500;
const E = up(S), T = LAW === 'now' ? Math.floor(0.92 * LIM / 1000) * 1000 : E - 2 * S, K = LAW === 'now' ? T / 2 : T - 4 * S;
const SA = LAW === 'now' ? 1000 : up(500) <= 5000 ? 500 : up(1000) <= 11000 ? 1000 : 2000, EA = up(SA);   // AUTO's step and end
const KEY_DEG = 7;

const rad = d => d * Math.PI / 180;
const f = n => (Math.round(n * 100) / 100).toString();
const P = (r, a) => [r * Math.sin(rad(a)), -r * Math.cos(rad(a))];
function sector(r1, r2, a0, a1) {
  const large = (a1 - a0) > 180 ? 1 : 0;
  const [x0, y0] = P(r2, a0), [x1, y1] = P(r2, a1), [x2, y2] = P(r1, a1), [x3, y3] = P(r1, a0);
  return `M${f(x0)} ${f(y0)}A${r2} ${r2} 0 ${large} 1 ${f(x1)} ${f(y1)}L${f(x2)} ${f(y2)}A${r1} ${r1} 0 ${large} 0 ${f(x3)} ${f(y3)}Z`;
}
const lin2s = v => { const c = v <= 0.0031308 ? 12.92 * v : 1.055 * Math.pow(v, 1 / 2.4) - 0.055; return Math.round(255 * Math.min(1, Math.max(0, c))); };
const s2lin = c => { c /= 255; return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); };
const lum = ([r, g, b]) => 0.2126 * s2lin(r) + 0.7152 * s2lin(g) + 0.0722 * s2lin(b);
const hex = ([r, g, b]) => '#' + [r, g, b].map(v => v.toString(16).padStart(2, '0')).join('').toUpperCase();
function atLum(base, L) { const k = L / lum(base); return hex(base.map(c => lin2s(s2lin(c) * k))); }

const sportA = rpm => rpm <= K ? -180 + rpm * (60 / K) : -120 + (rpm - K) * (120 / (T - K));
const autoA = rpm => LAW === 'now' ? -180 + 300 * rpm / EA : -180 + 30 * rpm / SA;
const KEY_A = (sportA(E) + sportA(E - S)) / 2;      // the strobing keystone: midway between the last two numerals
// numerals: [thousands, angle]; under the knee one mark in the middle, numbered only when it is a whole thousand
const NUMS = LAW === 'now'
  ? [...Array(E / 1000 + 1).keys()].filter(n => n * 1000 >= K || (n % 2 === 0 && sportA(n * 1000) < -137)).map(n => [n, sportA(n * 1000)])
  : [[0, -180], [K / 2 % 1000 === 0 ? K / 2000 : '', -150], ...[...Array(7).keys()].map(i => [(K + i * S) / 1000, -120 + 30 * i])];
const HALVES = LAW === 'now' ? [...Array(E / 500).keys()].map(i => i * 500).filter(r => r % 1000 && r > K).map(sportA) : [...Array(8).keys()].map(i => -165 + 30 * i);

// ---- levels ------------------------------------------------------------------
const PALE = [176, 206, 255];                      // the meter's blue-white lettering on SPORT (photo 1); white on AUTO (photos 3 and 13)
const lettering = st => st.mode === 'AUTO' ? [236, 243, 255] : PALE;
// The shared Face light (common/face_light.rs, Lead · Design 2026-12-22): Dim is sqrt(real x dark), Dark is 0.195 for print
const STILL_DARK = 0.195, dimOf = v => Math.sqrt(v * STILL_DARK);
const FACE = { real: 0.72, dim: dimOf(0.72), dark: 0.012 };
const WHITE = { real: 0.72, dim: dimOf(0.72), dark: STILL_DARK };   // the screen has one white: the face, AUTO's numerals, SPORT, the AUTO box, the ring's marks
const PRINT = { real: 0.60, dim: dimOf(0.60), dark: STILL_DARK };   // printed scales outside the face: one constant level (v4 asks for it)
const C = {
  live: '#EAF2FF', gear: '#FFFFFF', ink: '#0B0C10', half: '#6482BE', fine: '#5E6E94',
  needle: '#2F74F0', needleCore: '#8FBBFF', needleIn: '#0B1E6E',
  g1: '#26D366', g2: '#FFB21E', g3: '#FF4A1C', hot: '#FFF3E6', bath: '#C40408', bathHi: '#CE070A',   /* photo 14: a flat, deep red */
  redRest: '#D93A22', redLit: '#FF4524', edge: [70, 110, 190],
};
const stageCol = s => [null, C.g1, C.g2, C.g3, C.hot, C.hot][s];
const stageOf = (rpm, onLim) => onLim ? 5 : rpm >= SHIFT ? 4 : rpm >= ST[2] ? 3 : rpm >= ST[1] ? 2 : rpm >= ST[0] ? 1 : 0;

// ---- lettering: size by cap height, not by em ----------------------------------
// numerals of the SPORT face: A near the real weight and size, B heavier and larger for the glance floor
const NUM = process.env.NUM === 'B' ? { font: 'black', cap: 36 } : process.env.NUM ? { font: 'try', cap: +process.env.NUM.split(',')[2] } : { font: 'thin', cap: 30 };   // photo 14: stem 0.14 to 0.16 of the cap, Saira 500; the real cap is 25, 30 keeps 12 arcmin from the couch
const FONT = { heavy: ['Saira SemiCondensed', 800, 0.688, 0.62], black: ['Saira SemiCondensed', 900, 0.688, 0.62], thin: ['Saira', 500, 0.688, 0.668], semi: ['Saira', 600, 0.688, 0.668], bold: ['Inter Tight', 700, 0.728, 0.66], sport: ['Saira SemiCondensed', 700, 0.688, 0.62] };
if ((process.env.NUM || '').includes(',')) FONT.try = [process.env.NUM.split(',')[0], +process.env.NUM.split(',')[1], 0.688, 0.668];   // look tests: NUM=family,weight,cap
const xml = t => String(t).replace(/&/g, '&amp;').replace(/</g, '&lt;');
// (x, y) is the anchor on the cap's middle line
function text(t, x, y, cap, o = {}) {
  const [fam, wt, ch] = FONT[o.font || 'thin'];
  const size = cap / ch, by = y + cap / 2;
  const halo = o.halo ? ` stroke="${o.haloCol || '#000'}" stroke-width="${o.halo}" stroke-linejoin="round" paint-order="stroke"` : '';
  const ls = o.track ? ` letter-spacing="${f(o.track * cap)}"` : '';
  return `<text x="${f(x)}" y="${f(by)}" text-anchor="${o.anchor || 'middle'}" font-family="${fam}" font-weight="${wt}" font-size="${f(size)}" fill="${o.col || '#FFF'}"${ls}${halo}${o.op ? ` opacity="${o.op}"` : ''}${o.filter ? ` filter="url(#${o.filter})"` : ''}>${xml(t)}</text>`;
}
// tabular digits: every digit in one cell; punctuation in a narrow one
function digits(t, x, y, cap, o = {}) {
  const [, , ch, adv] = FONT[o.font || 'thin'];
  const cell = cap / ch * adv * (o.cell || 1), nar = cell * 0.46;
  const ws = [...String(t)].map(c => /[0-9]/.test(c) ? cell : c === ' ' ? cell * 0.6 : nar);
  const w = ws.reduce((a, b) => a + b, 0);
  let px = o.anchor === 'start' ? x : o.anchor === 'end' ? x - w : x - w / 2, s = '';
  [...String(t)].forEach((c, i) => { if (c !== ' ') s += text(c, px + ws[i] / 2, y, cap, { ...o, anchor: 'middle' }); px += ws[i]; });
  return s;
}

// ---- defs --------------------------------------------------------------------
const stops = (list) => list.map(([o, c, a]) => `<stop offset="${o}" stop-color="${c}"${a === undefined ? '' : ` stop-opacity="${a}"`}/>`).join('');
const DEFS = `<defs>
${[1.2, 2, 4, 7, 12].map(s => `<filter id="b${String(s).replace('.', '_')}" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="${s}"/></filter>`).join('')}
<radialGradient id="discBlue" cx="0" cy="0" r="${RD}" gradientUnits="userSpaceOnUse">${stops([[0, '#000'], [0.835, '#000'], [0.91, '#0E1C3E'], [0.967, '#2F539C'], [1, '#7FA6EE']])}</radialGradient>
<radialGradient id="discRed" cx="0" cy="0" r="${RD}" gradientUnits="userSpaceOnUse">${stops([[0, '#000'], [0.84, '#000'], [0.93, '#300305'], [0.977, '#960A0B'], [1, '#FF1E14']])}</radialGradient>
<radialGradient id="bath" cx="0" cy="0" r="${RF}" gradientUnits="userSpaceOnUse">${stops([[RD / RF, '#CE070A'], [0.80, C.bath], [0.95, C.bathHi], [1, '#A80307']])}</radialGradient>
<radialGradient id="rzRest" cx="0" cy="0" r="${RF}" gradientUnits="userSpaceOnUse">${stops([[RD / RF, '#C25A4A'], [0.78, '#D5442E'], [0.90, C.redRest], [1, C.redRest]])}</radialGradient>
<radialGradient id="rzLit" cx="0" cy="0" r="${RF}" gradientUnits="userSpaceOnUse">${stops([[RD / RF, '#FF9A84'], [0.78, '#FF5A36'], [0.90, C.redLit], [1, C.redLit]])}</radialGradient>
<radialGradient id="rzDark" cx="0" cy="0" r="${RF}" gradientUnits="userSpaceOnUse">${stops([[RD / RF, '#2A0805'], [1, '#48100A']])}</radialGradient>
<radialGradient id="autoGlow" cx="0" cy="0" r="206" gradientUnits="userSpaceOnUse">${stops([[0, '#01040B'], [0.68, '#02070F'], [0.717, '#071726'], [0.752, '#10293D'], [0.786, '#1E3D54'], [0.82, '#2C4F6B'], [0.856, '#315676'], [1, '#345F7C']])}</radialGradient>
<radialGradient id="autoRed" cx="0" cy="0" r="206" gradientUnits="userSpaceOnUse">${stops([[0.57, '#B01418', 0], [0.70, '#B81C1A', 0.5], [0.86, '#C8201C', 0.9], [1, '#D02A20', 1]])}</radialGradient>
</defs>`;

const BATH_INK = process.env.BATH || 'black';      // the shift bath's numerals: black with a white edge as on the real car (photo 14), or lit white
// ---- SPORT face ----------------------------------------------------------------
function sportFace(st) {
  const { rpm, stage } = st, fl = st.face || 'real', dark = fl === 'dark', bath = stage >= 4;
  const nA = sportA(rpm);
  let s = `<circle r="${RF}" fill="${bath ? 'url(#bath)' : atLum([240, 246, 255], FACE[fl])}"/>`;
  const rz0 = sportA(SHIFT), rz1 = Math.min(sportA(E), 120);
  // red zone over the whole annulus, shift_rpm to the scale end (ref_01: 9 to 10)
  if (!bath) {
    if (stage >= 3) s += `<path d="${sector(RD, RF, rz0, rz1)}" fill="${C.redLit}" opacity="0.55" filter="url(#b7)"/>`;
    s += `<path d="${sector(RD, RF, rz0, rz1)}" fill="url(#${stage >= 3 ? 'rzLit' : dark ? 'rzDark' : 'rzRest'})"${fl === 'dim' && stage < 3 ? ' opacity="0.8"' : ''}/>`;
  }
  // rev indicator band on the outermost track, stage-1 rpm to the needle
  if (stage >= 1 && stage <= 3) {
    const a0 = sportA(ST[0]);
    s += `<path d="${sector(BT0, BT1, a0, nA)}" fill="${stageCol(stage)}" opacity="0.6" filter="url(#b4)"/><path d="${sector(BT0, BT1, a0, nA)}" fill="${stageCol(stage)}"/>`;
  }
  // limiter: the red-sector arc is steady white-hot; only the keystone strobes (RL13)
  if (stage === 5) {
    const a0 = rz0 + 0.6, a1 = rz1 - 0.6, kc = KEY_A, kh = KEY_DEG / 2;
    s += `<path d="${sector(BT0 - 1, BT1, a0, a1)}" fill="#FFF" opacity="0.6" filter="url(#b4)"/><path d="${sector(BT0, BT1, a0, a1)}" fill="#FFF"/>`;
    if (!st.strobeOn) s += `<path d="${sector(BT0, BT1, kc - kh, kc + kh)}" fill="#2A0806"/>`;
  }
  const lit = bath && BATH_INK === 'white', ink = lit ? '#FFF4EC' : dark && !bath ? atLum(PALE, STILL_DARK) : C.ink, hal = bath && !lit ? (dark ? 13 : 9) : 0;   // photo 14: the white edge is as wide as the stroke
  // 100 rpm fine ticks (3 deg), 500 rpm half ticks, numbered majors from the lip inward
  for (let i = 0; i <= 80; i++) {
    const a = -180 + i * 3; if (a > rz1 + 0.01) break;
    if (i % 5 === 0 || (bath && BATH_INK !== 'white')) continue;   // the red face of photo 14 has no 100 rpm ticks
    const [x0, y0] = P(209.5, a), [x1, y1] = P(206, a);
    s += `<path d="M${f(x0)} ${f(y0)}L${f(x1)} ${f(y1)}" stroke="${bath ? '#6A0305' : dark ? atLum(PALE, 0.10) : C.fine}" stroke-width="1.5"/>`;
  }
  const num = dark ? { font: 'heavy', cap: 39 } : NUM;
  const inkAt = a => dark && !bath && stage >= 3 && a >= rz0 ? C.ink : ink;
  const major = (a) => { const [x0, y0] = P(RF - 0.6, a), [x1, y1] = P(203.5, a); const d = `M${f(x0)} ${f(y0)}L${f(x1)} ${f(y1)}`; return (bath && !lit ? `<path d="${d}" stroke="#FFF3EE" stroke-width="9.4" stroke-linecap="round"/>` : '') + `<path d="${d}" stroke="${inkAt(a)}" stroke-width="3.6"/>`; };
  const half = (a) => { const [x0, y0] = P(221, a), [x1, y1] = P(204.5, a); return (bath && !lit ? `<path d="M${f(x0)} ${f(y0)}L${f(x1)} ${f(y1)}" stroke="#FF9A94" stroke-width="5.2" stroke-linecap="round"/>` : '') + `<path d="M${f(x0)} ${f(y0)}L${f(x1)} ${f(y1)}" stroke="${bath ? '#2A0204' : dark ? atLum(PALE, 0.12) : C.half}" stroke-width="2"/>`; };
  for (const a of HALVES) s += half(a);
  for (const [n, a] of NUMS) {
    if (a > 120.01) continue;
    s += major(a); if (n === '') continue;
    const cap = Number.isInteger(+n) ? num.cap : num.cap * 0.72, [x, y] = P(RN, a);      // 3.5 is as wide as 10
    if (!bath && !dark && a > rz0 - 6) s += text(n, x, y, cap, { col: '#FFF1EC', font: num.font, halo: 7, haloCol: '#FFF1EC', op: 0.75, filter: 'b2' });
    s += text(n, x, y, cap, { col: inkAt(a), font: num.font, halo: hal, haloCol: '#FFF3EE' });
  }
  // x1000 r/min to the right of the 0, as printed on the real face
  s += text('×1000', 44, 171, 9.5, { col: ink, font: 'thin', halo: hal ? 4 : 0, haloCol: '#FFF3EE' }) + text('r/min', 42, 185, 9.5, { col: ink, font: 'thin', halo: hal ? 4 : 0, haloCol: '#FFF3EE' });
  // limiter mark at limiter_rpm on the outer track
  const la = sportA(LIM), [lx0, ly0] = P(RF - 0.6, la), [lx1, ly1] = P(BT0 - 1, la);
  if (stage < 5) s += `<path d="M${f(lx0)} ${f(ly0)}L${f(lx1)} ${f(ly1)}" stroke="${bath ? '#FFE9E2' : dark ? '#9A2A22' : '#7A0D0A'}" stroke-width="3.6"/>`;
  // the disc's blue edge is still light too: 0.37 at its rim, so it follows the Face light; the red one is the shift, a live light
  const rim = 0.37, k = fl === 'real' ? 1 : (fl === 'dim' ? dimOf(rim) : STILL_DARK) / rim;
  s += `<circle r="${RD}" fill="#000"/><circle r="${RD}" fill="url(#${bath ? 'discRed' : 'discBlue'})"${bath || k === 1 ? '' : ` opacity="${f(Math.pow(k, 1 / 2.2))}"`}/>`;
  return { s, nA };
}

// ---- AUTO face (ref_13, sampled: annulus rgb 52,95,124, soft inner edge r 176 to 142) --------------
function autoFace(st) {
  const { rpm, stage } = st, A = autoA, pr = atLum([236, 243, 255], WHITE[st.face || 'real']), fl = st.face || 'real';
  let s = `<circle r="${RF}" fill="#00030A"/><circle r="206" fill="url(#autoGlow)"${fl === 'real' ? '' : ` opacity="${fl === 'dim' ? 0.7 : 0.4}"`}/>`;
  s += `<path d="${sector(118, 206, A(SHIFT), A(EA))}" fill="url(#autoRed)" opacity="${stage >= 3 ? 1 : 0.55}"/>`;
  s += `<path d="${sector(BT0, BT1, A(SHIFT), A(EA))}" fill="${stage >= 3 ? C.redLit : '#C22A1A'}"/>`;
  if (stage >= 1 && stage <= 3) s += `<path d="${sector(BT0, BT1, A(ST[0]), A(rpm))}" fill="${stageCol(stage)}" opacity="0.6" filter="url(#b4)"/><path d="${sector(BT0, BT1, A(ST[0]), A(rpm))}" fill="${stageCol(stage)}"/>`;
  const NA = EA / SA, dA = (A(EA) + 180) / NA;      // numbered steps and their angle
  for (let i = 0; i <= NA * 10; i++) {
    const a = -180 + i * dA / 10; if (i % 10 === 0) continue;
    const [x0, y0] = P(211.5, a), [x1, y1] = P(207, a);
    s += `<path d="M${f(x0)} ${f(y0)}L${f(x1)} ${f(y1)}" stroke="${pr}" stroke-width="${i % 5 ? 1.6 : 2.4}"/>`;
  }
  for (let n = 0; n <= NA; n++) {
    const a = A(n * SA), [x0, y0] = P(212, a), [x1, y1] = P(206.5, a), [x2, y2] = P(197.5, a), [x, y] = P(176, a);
    s += `<path d="M${f(x1)} ${f(y1)}L${f(x2)} ${f(y2)}" stroke="#04070C" stroke-width="3.6"/><path d="M${f(x0)} ${f(y0)}L${f(x1)} ${f(y1)}" stroke="${pr}" stroke-width="5"/>`;
    s += text(n * SA / 1000, x, y, 21, { col: pr, font: 'bold' });
    if (n < NA) { const h = A((n + 0.5) * SA), [u0, v0] = P(183, h), [u1, v1] = P(174, h); s += `<path d="M${f(u0)} ${f(v0)}L${f(u1)} ${f(v1)}" stroke="#0A141E" stroke-width="2"/>`; }
  }
  s += text('×1000', 42, 168, 10, { col: pr, font: 'thin' }) + text('RPM', 42, 182, 10, { col: pr, font: 'thin' });
  return { s, nA: A(rpm) };
}

// ---- the long needle: from under the gear to a point on the scale --------------------
function needle(a, auto) {
  const tip = auto ? 206 : 207, r0 = 30, c = auto ? ['#FF7A2A', '#FFD08A', '#7A0F0A'] : [C.needle, C.needleCore, C.needleIn];
  const id = 'nd', w = [2.3, 4.6, 0.7];                         // half-widths at r0, at the disc edge, at the tip
  const poly = (k) => `M${f(-w[0] * k)} ${-r0}L${f(-w[1] * k)} ${-RD}L${f(-w[2] * k)} ${-tip}L${f(w[2] * k)} ${-tip}L${f(w[1] * k)} ${-RD}L${f(w[0] * k)} ${-r0}Z`;
  return `<linearGradient id="${id}" x1="0" y1="${-r0}" x2="0" y2="${-tip}" gradientUnits="userSpaceOnUse">${stops([[0, c[2], 0], [0.18, c[2], 0.9], [0.52, c[0], 1], [1, c[0], 1]])}</linearGradient>` +
    `<linearGradient id="${id}c" x1="0" y1="${-r0}" x2="0" y2="${-tip}" gradientUnits="userSpaceOnUse">${stops([[0, c[1], 0], [0.3, c[1], 0.1], [0.62, c[1], 0.95], [0.70, c[1], auto ? 0.9 : 0.9], [0.76, c[1], auto ? 0.9 : 0.25], [1, c[1], auto ? 0.9 : 0.15]])}</linearGradient>` +
    `<g transform="rotate(${f(a)})"><path d="${poly(1.5)}" fill="url(#${id})" opacity="0.5" filter="url(#b4)"/><path d="${poly(1)}" fill="url(#${id})"/><path d="${poly(0.34)}" fill="url(#${id}c)"/></g>`;
}
function ghost(a, auto) {      // the Rev Peak afterimage: the whole needle at the peak, in the opposite colour (blue needle, red ghost; red needle, blue ghost)
  const tip = auto ? 206 : 207, r0 = 60, c = auto ? '#3F86FF' : '#F0301A', w = [2.6, 4.2, 0.7];
  return `<linearGradient id="gh" x1="0" y1="${-r0}" x2="0" y2="${-tip}" gradientUnits="userSpaceOnUse">${stops([[0, c, 0], [0.45, c, 0.55], [1, c, 0.85]])}</linearGradient>` +
    `<g transform="rotate(${f(a)})"><path d="M${-w[0]} ${-r0}L${-w[1]} ${-RD}L${-w[2]} ${-tip}L${w[2]} ${-tip}L${w[1]} ${-RD}L${w[0]} ${-r0}Z" fill="url(#gh)"/></g>`;
}

// ---- centre stack --------------------------------------------------------------------
function carIcon(x, y, ty) {
  // top view, nose up: body, glass, four tyres (tyre temperature)
  const b = '#C9D8F2';
  let s = `<g transform="translate(${x} ${y})">`;
  [[-16, -24], [16, -24], [-16.5, 22], [16.5, 22]].forEach(([tx, tz], i) => { s += `<rect x="${tx - 3.4}" y="${tz - 8}" width="6.8" height="16" rx="2.4" fill="${ty[i]}"/>`; });
  s += `<path d="M0 -40C8 -40 12.5 -37 13.5 -30L14 -16C12.5 -10 12.5 -4 13 2L15 14L14.5 32C13.5 38 8 40 0 40C-8 40 -13.5 38 -14.5 32L-15 14L-13 2C-12.5 -4 -12.5 -10 -14 -16L-13.5 -30C-12.5 -37 -8 -40 0 -40Z" fill="${b}"/>`;
  s += `<path d="M-9.5 -10C-5 -14 5 -14 9.5 -10L7.6 0C4 -2 -4 -2 -7.6 0Z" fill="#0A0E18"/><path d="M-8 18C-4 16.4 4 16.4 8 18L9.4 27C5 30 -5 30 -9.4 27Z" fill="#0A0E18"/>`;
  s += `<path d="M-10.8 -8L-8.8 1L-9 16L-11.6 20Z M10.8 -8L8.8 1L9 16L11.6 20Z" fill="#0A0E18" opacity="0.8"/>`;
  return s + '</g>';
}
function centre(st, mode) {
  const { mph, gear, stage, lapTxt } = st, pr = atLum(lettering(st), PRINT[st.face || 'real']);
  const g = gear === 0 ? 'R' : gear === 11 ? 'N' : String(gear), H = { halo: 7 };
  let s = '';
  s += digits(mph, 0, -88, 48, { col: C.live, font: 'thin', cell: 0.92, ...H });
  s += text('MPH', 0, -50.5, 13, { col: pr, font: mode === 'AUTO' ? 'bold' : 'thin', track: mode === 'AUTO' ? -0.02 : 0, halo: 4 });
  s += `<path d="M-75 -34H75" stroke="${pr}" stroke-width="2"/>`;
  if (st.gearPulse) s += text(g, 0, 4, 60, { col: C.redLit, font: 'bold', op: 0.75, filter: 'b7' });
  s += text(g, 0, 4, 60, { col: C.gear, font: 'bold', ...H });
  // the R N D row of the real meter: R cut out of a dim blue box, D a dim blue letter
  if (gear === 11) {
    const dimB = atLum([92, 116, 200], 0.10);
    s += `<rect x="-59.5" y="-3" width="17.5" height="22" fill="${dimB}"/>` + text('R', -50.6, 8, 15.5, { col: '#02040A', font: 'bold' }) + text('D', 51, 8, 21, { col: dimB, font: 'bold' });
  }
  if (mode === 'AUTO') {
    s += `<rect x="-34" y="41.5" width="68" height="19" rx="3.5" fill="${atLum([240, 246, 255], WHITE[st.face || 'real'])}"/>` + text('AUTO', 0, 51, 11.7, { col: '#05070C', font: 'semi' });
    s += carIcon(112, 0, st.tyres);
  } else {
    s += text('SPORT', 0, 50, 14.9, { col: atLum([245, 248, 255], WHITE[st.face || 'real']), font: 'sport', track: -0.023, halo: 4 });
  }
  s += st.free ? text('TRIP A', -26, 77, 14, { col: C.live, anchor: 'end', halo: 4 }) + text(st.trip, -8, 77, 14, { col: C.live, anchor: 'start', halo: 4 })
    : digits(lapTxt, 0, 77, SW, { col: C.live, font: 'semi', halo: 4 });
  return s;   // the logo zone (0, 107) is drawn by compose_v4.py from the shipped logo file
}

// ---- side gauges, measured on ref_13 (4K px from the dial centre) --------------------------
// outer line: a circle through (-320.8,-182), (-381,-39) / (-378.5,46), (-290,208)
const WG = { cx: -107, r: 277 };
const wx = y => WG.cx - Math.sqrt(WG.r * WG.r - y * y);
function arcLine(y0, y1, off = 0) { const r = WG.r - off; const X = y => WG.cx - Math.sqrt(r * r - y * y); return { X, d: `M${f(X(y0))} ${f(y0)}A${r} ${r} 0 0 0 ${f(X(y1))} ${f(y1)}` }; }
function bar(y0, y1, off0, off1) {  // between two offsets from the outer line, with horizontal ends
  const a = WG.r - off0, b = WG.r - off1, X = (r, y) => WG.cx - Math.sqrt(r * r - y * y);
  return `M${f(X(a, y0))} ${f(y0)}A${a} ${a} 0 0 0 ${f(X(a, y1))} ${f(y1)}L${f(X(b, y1))} ${f(y1)}A${b} ${b} 0 0 1 ${f(X(b, y0))} ${f(y0)}Z`;
}
const pl = (pts, y) => { for (let i = 1; i < pts.length; i++) if (y <= pts[i][0] || i === pts.length - 1) { const [a, b] = [pts[i - 1], pts[i]]; return a[1] + (b[1] - a[1]) * Math.max(0, Math.min(1, (y - a[0]) / (b[0] - a[0]))); } };
const TEMP = [[40, -42], [70, -72], [100, -143], [130, -206]];      // the real gauge's own spacing: 40-70 tight, 70-130 open
function axleIcon(x, y, front, on, off) {
  let s = `<g transform="translate(${x} ${y})">`;
  [[-9.5, -10, front], [9.5, -10, front], [-9.5, 10, !front], [9.5, 10, !front]].forEach(([a, b, l]) => { s += `<rect x="${a - 3}" y="${b - 5.5}" width="6" height="11" rx="1.8" fill="${l ? on : off}"/>`; });
  s += `<path d="M-6 -${front ? 10 : 10}H6M-6 10H6M0 -10V10" stroke="${off}" stroke-width="2"/><path d="M-6 ${front ? -10 : 10}H6" stroke="${on}" stroke-width="2.4"/><path d="M-3.4 -15.5L0 -20L3.4 -15.5" fill="none" stroke="${off}" stroke-width="2"/>`;
  // thermometer
  s += `<g transform="translate(22 0)" stroke="${on}" fill="none" stroke-width="2"><path d="M-2.6 4V-12a2.6 2.6 0 0 1 5.2 0V4a5.2 5.2 0 1 1 -5.2 0Z"/><circle cy="8.2" r="2.4" fill="${on}" stroke="none"/><path d="M5.6 -11H9M5.6 -6.5H9M5.6 -2H9" stroke-width="1.7"/></g>`;
  return s + '</g>';
}
function pumpIcon(x, y, on) {  // the real one: a solid pump with a window, its hose, and the arrow to the filler side
  return `<g transform="translate(${x} ${y})"><path d="M-22 0.5L-14.6 -4.6V5.6Z" fill="${on}"/><path fill-rule="evenodd" d="M-9.6 13V-11.4a3 3 0 0 1 3 -3H4.4a3 3 0 0 1 3 3V13Z M-5.8 -10.4H3.6V-3.4H-5.8Z" fill="${on}"/><path d="M-11.6 13.2H9.4V16.2H-11.6Z" fill="${on}"/><path d="M7.4 1.6H9.6a2.6 2.6 0 0 1 2.6 2.6V9.4a2.6 2.6 0 0 0 5.2 0V-4.6L12.6 -11.6" fill="none" stroke="${on}" stroke-width="2.7" stroke-linejoin="round"/><path d="M10.4 -9.2L15.8 -4.4V0.4L12 -2.6Z" fill="${on}"/></g>`;
}
function torqueIcon(x, y, on) {  // a shaft end and the turning arrow
  return `<g transform="translate(${x} ${y})"><circle r="4.4" fill="none" stroke="${on}" stroke-width="2.4"/><path d="M-12.2 6.4A13.8 13.8 0 1 1 10.4 9.1" fill="none" stroke="${on}" stroke-width="2.6"/><path d="M4.4 11.8L15 13.4L12.4 2.6Z" fill="${on}"/></g>`;
}
// the two values on the ring's axis, 371 px out: the game has no outside temperature and no clock
const EM = { LAP: 1.871, POS: 1.974, AVG: 2.018, h: 0.593 };      // advance widths of Saira 600, em
const SW = +(process.env.SW || 19.5), MC = +(process.env.MC || 22);
function middle(L, st, pr, LF, dk) {
  const [word, val, unit] = st.free ? (L ? ['AVG', st.avg, ''] : ['', st.drive, 'h']) : (L ? ['LAP', st.lap, ''] : ['POS', st.pos, '']);
  const cw = MC / 0.688 * 0.668, vw = [...val].reduce((a, c) => a + (/[0-9]/.test(c) ? cw : cw * 0.46), 0), w = word || unit;
  const lw = EM[w] * 14 / 0.688, tot = lw + 4 + vw, k = Math.min(1, 95 / tot), cap = MC * k, lc = (dk ? 17 : 14) * k;
  const x0 = L ? -371 : 371 - tot * k;
  return (word ? text(word, x0, 1, lc, { col: pr, font: LF, anchor: 'start' }) : '') + digits(val, x0 + (word ? (lw + 4) * k : 0), 1, cap, { col: C.gear, font: 'semi', anchor: 'start' }) +
    (unit ? text(unit, x0 + (vw + 4) * k, 1 + (cap - lc) / 2, lc, { col: pr, font: LF, anchor: 'start' }) : '');
}
function wing(side, st) {
  const L = side === 'L', m = L ? 1 : -1, pr = atLum(lettering(st), PRINT[st.face || 'real']), line = atLum([120, 160, 214], (PRINT[st.face || 'real']) * 0.27);
  const redC = atLum([200, 40, 28], (PRINT[st.face || 'real']) * 0.15), live = st.mode === 'AUTO' ? '#E4EDFF' : '#C4DCFF';
  let g = '', t = '';                                       // g is mirrored for the right side, t is not
  const X = x => m * x, A = L ? 'start' : 'end';
  // upper gauge: arc, red shoulder and hook at the top, hook at the bottom
  const up = arcLine(-182, -42);
  const vals = L ? st.tf : st.tr, yv = pl(TEMP, vals);
  g += `<path d="${up.d}H${f(up.X(-42) + 30)}" fill="none" stroke="${line}" stroke-width="2.6"/>`;
  g += `<path d="M${f(up.X(-182))} -182L-299 -206.5H-274" fill="none" stroke="${redC}" stroke-width="2.6"/>`;
  const hot = vals >= 110;
  g += `<path d="${bar(Math.max(yv, -181), -44.5, 4, 17)}" fill="${hot ? '#FFB21E' : live}"/>`;
  const dk = st.face === 'dark', LF = dk ? 'heavy' : 'semi', up1 = c => dk ? c + 4 : c;
  const lab = (y, txt, cap, x0, o = {}) => { g += `<path d="M${f(x0)} ${y}h9" stroke="${o.red ? redC : pr}" stroke-width="2.2"/>`; if (txt) t += text(txt, X(x0 + 13), y, up1(cap), { col: pr, anchor: A, font: LF }); };
  const in0 = y => WG.cx - Math.sqrt((WG.r - 17) ** 2 - y * y) + 5;
  lab(-42.5, '40', 16, in0(-44));
  lab(-72, '70', 14, in0(-72));
  lab(-143, '100', 14, in0(-143));
  if (L) { g += `<path d="M-276 -206.5h9" stroke="${pr}" stroke-width="2.2"/>`; t += text('130°C', -262, -206, up1(16), { col: pr, font: LF, anchor: 'start' }); }
  else { g += `<path d="M-276 -206.5h9" stroke="${pr}" stroke-width="2.2"/>`; t += text('130°C', 262, -206, up1(16), { col: pr, font: LF, anchor: 'end' }); }
  t += axleIcon(X(-297) - (L ? 8 : 14), -104, L, pr, atLum(PALE, 0.10));
  t += middle(L, st, pr, LF, dk);
  // lower gauge
  const lo = arcLine(46, 208), yf = 205.5 - (205.5 - 48) * (L ? st.fuel : st.tq), low = L && st.fuel < 0.15;
  g += `<path d="M${f(lo.X(46) + 28)} 46H${f(lo.X(46))}A${WG.r} ${WG.r} 0 0 0 ${f(lo.X(208))} 208H${f(lo.X(208) + 30)}" fill="none" stroke="${line}" stroke-width="2.6"/>`;
  g += `<path d="${bar(yf, 205.5, 4, 17)}" fill="${low ? '#FFB21E' : live}"/>`;
  const yq = k => 205.5 - (205.5 - 48) * k;
  lab(46.5, L ? '1/1' : '8', dk ? 20 : 16.5, in0(48)); lab(yq(0.75), '', 0, in0(yq(0.75))); lab(yq(0.5), L ? '' : '4', 14, in0(yq(0.5))); lab(yq(0.25), '', 0, in0(yq(0.25)));
  lab(205, L ? 'E' : '0', dk ? 19.5 : 16.5, f(lo.X(208) + 30) * 1);
  t += L ? `<g transform="translate(-285 109) scale(${dk ? 1.35 : 1})">${pumpIcon(0, 0, low ? '#FFB21E' : pr)}</g>` : torqueIcon(276, 97, pr);
  if (!L) t += text('×100lb-ft', dk ? 180 : 184, dk ? 230 : 222.5, dk ? 15.5 : 13, { col: pr, font: LF, anchor: 'start' });   // kW drivers read x100Nm
  return (L ? g : `<g transform="scale(-1 1)">${g}</g>`) + t;
}

// ---- compose -----------------------------------------------------------------------------
function frame(st) {
  const mode = st.mode || 'SPORT', face = mode === 'AUTO' ? autoFace(st) : sportFace(st);
  let b = `<g transform="translate(${CX} ${CY})">` + (st.osd ? '' : wing('L', st) + wing('R', st)) + `</g><g transform="translate(${CX + (st.slide || 0)} ${CY})">`;
  b += face.s;
  if (st.ghost) b += ghost(mode === 'AUTO' ? autoA(st.ghost) : sportA(st.ghost), mode === 'AUTO');
  b += needle(face.nA, mode === 'AUTO') + centre(st, mode) + '</g>';
  if (st.osd) b += `<rect x="1180" y="1560" width="430" height="470" rx="18" fill="#05070C" stroke="#2A3550" stroke-width="2"/><text x="1395" y="1800" text-anchor="middle" font-family="Titillium Web" font-weight="600" font-size="24" fill="#5E6880">OSD panel (fh6-osd)</text>`;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><rect width="3840" height="2160" fill="#000"/>${DEFS}${b}</svg>`;
}
// which pipes in the ring are lit, clock position by clock position (compose_v4.py draws them)
// The ring's marks at rest. PIPES=lit: white like the real ring's, giving way as the revs rise (60 to 75 % of the shift
// point), so from stage 1 on the ring reads as in v3.3. Otherwise 0.19 throughout (rev-limiter spec RL18).
const LIT_PIPES = process.env.PIPES === 'lit';
function restL(st) {
  const lo = st.face === 'dark' ? 0.10 : 0.19; if (!LIT_PIPES) return lo;
  const k = Math.min(1, Math.max(0, (st.rpm / SHIFT - 0.60) / 0.15)); return WHITE[st.face || 'real'] * (1 - k) + lo * k;
}
function pipes(st) {
  const auto = st.mode === 'AUTO', S = st.stage, dark = st.face === 'dark', endA = auto ? autoA(EA) : sportA(E), out = [];
  for (let c = 0; c < 12; c++) {
    let a = c * 30; if (a > 180) a -= 360; if (a === 180) a = -180;
    const on = a <= endA + 0.1;
    let p = { L: on ? restL(st) : 0, col: on && Math.abs(a - endA) < 0.1 ? 'red' : 'white' };
    const order = { 10: 1, 2: 1, 11: 2, 1: 2, 0: 3 };
    if (S >= 1 && S <= 3 && !(dark && S < 3) && order[c] && order[c] <= S) p = { L: 1, col: ['', 'g1', 'g2', 'g3'][S] };
    if (S === 4) p = [10, 11, 0, 1, 2].includes(c) ? { L: 1, col: 'hot' } : { L: on ? 0.16 : 0, col: 'red' };
    if (S === 5) p = { L: 1, col: 'hot' };
    out.push(p);
  }
  return out;
}

const TY = { cool: '#4C7DFF', ok: '#36D47A', warm: '#FFB21E', hot: '#FF3A2E' };
const base = { tf: 86, tr: 92, fuel: 0.62, tq: 0.30, lap: '2', pos: '3', free: false, avg: '61', drive: '0:41', trip: '42.6 mi', tyres: [TY.ok, TY.ok, TY.ok, TY.ok] };
const mk = o => { const st = { ...base, ...o }; if (!o.stage && o.face === undefined) { st.rpm *= LIM / 8700; if (st.ghost) st.ghost *= LIM / 8700; } st.stage = stageOf(st.rpm, !!st.onLim); return st; };
const STATES = {
  '01_idle': mk({ free: true, avg: '58', fuel: 1, rpm: 900, gear: 11, mph: 0, tf: 58, tr: 60, tq: 0.04, lapTxt: '0:00:00.00', tyres: [TY.cool, TY.cool, TY.cool, TY.cool], lap: '1' }),
  '02_mid_cruise': mk({ rpm: 5200, gear: 4, mph: 118, lapTxt: '0:01:12.48', tq: 0.36 }),
  '03_redline_strobe': mk({ rpm: 8680, gear: 5, mph: 152, onLim: true, strobeOn: true, gearPulse: true, lapTxt: '0:01:31.06', tf: 104, tr: 109, tq: 0.88, tyres: [TY.warm, TY.warm, TY.ok, TY.ok] }),
  '03b_redline_strobe_off': mk({ rpm: 8680, gear: 5, mph: 152, onLim: true, strobeOn: false, gearPulse: true, lapTxt: '0:01:31.06', tf: 104, tr: 109, tq: 0.88, tyres: [TY.warm, TY.warm, TY.ok, TY.ok] }),
  '04_drift_braking': mk({ rpm: 7100, gear: 3, mph: 74, ghost: 7950, lapTxt: '0:01:44.92', tf: 108, tr: 124, tq: 0.22, fuel: 0.12, tyres: [TY.warm, TY.warm, TY.hot, TY.hot] }),
  's0_rest_6000': mk({ rpm: 6000, gear: 4, mph: 131, lapTxt: '0:01:20.02', tq: 0.7 }),
  's1_stage1_6600': mk({ rpm: 6600, gear: 4, mph: 140, lapTxt: '0:01:20.40', tq: 0.78 }),
  's2_stage2_7400': mk({ rpm: 7400, gear: 4, mph: 151, lapTxt: '0:01:20.81', tq: 0.84 }),
  's3_stage3_8000': mk({ rpm: 8000, gear: 4, mph: 160, lapTxt: '0:01:21.17', tq: 0.86 }),
  's4_shift_8460': mk({ rpm: 8460, gear: 4, mph: 166, lapTxt: '0:01:21.44', tq: 0.84 }),
  's5_limiter_on': mk({ rpm: 8680, gear: 4, mph: 168, onLim: true, strobeOn: true, gearPulse: true, lapTxt: '0:01:21.60', tq: 0.8 }),
  's5b_limiter_off': mk({ rpm: 8680, gear: 4, mph: 168, onLim: true, strobeOn: false, gearPulse: true, lapTxt: '0:01:21.60', tq: 0.8 }),
  '05_auto_cruise': mk({ mode: 'AUTO', free: true, rpm: 5200, gear: 4, mph: 118, tq: 0.36 }),
  '05b_auto_stage2': mk({ mode: 'AUTO', lapTxt: '0:01:20.81', rpm: 7400, gear: 4, mph: 151, tq: 0.8 }),
  '06_osd_ring_slide': mk({ mode: 'AUTO', free: true, rpm: 900, gear: 11, mph: 0, slide: 124, osd: true, tq: 0.04 }),
  'ref01_pose': mk({ rpm: 6750, gear: 3, mph: 129, lapTxt: '0:00:00.00', tf: 93, tr: 104, tq: 0.8, fuel: 0.44 }),
};
const D = { face: 'dark' };
Object.assign(STATES, {
  'dim_02_mid_cruise': mk({ ...STATES['02_mid_cruise'], face: 'dim' }), 'dim_s4_shift_8460': mk({ ...STATES['s4_shift_8460'], face: 'dim' }),
  'dark_s0_rest_6000': mk({ ...STATES['s0_rest_6000'], ...D }), 'dark_s1_stage1_6600': mk({ ...STATES['s1_stage1_6600'], ...D }),
  'dark_s2_stage2_7400': mk({ ...STATES['s2_stage2_7400'], ...D }), 'dark_s3_stage3_8000': mk({ ...STATES['s3_stage3_8000'], ...D }),
  'dark_s4_shift_8460': mk({ ...STATES['s4_shift_8460'], ...D }), 'dark_s5_limiter_on': mk({ ...STATES['s5_limiter_on'], ...D }),
  'dark_s5b_limiter_off': mk({ ...STATES['s5b_limiter_off'], ...D }),
});
STATES['ref01_pose'].stage = 0;   // the photo's car is at rest on its own shift points

fs.mkdirSync(OUT, { recursive: true });
const only = process.argv[3] ? process.argv[3].split(',') : null, info = {};
for (const [k, st] of Object.entries(STATES)) {
  if (!only || only.includes(k)) fs.writeFileSync(path.join(OUT, `${k}.svg`), frame(st));
  info[k] = { rpm: st.rpm, stage: st.stage, gear: st.gear, mph: st.mph, mode: st.mode || 'SPORT', face: st.face || 'real', slide: st.slide || 0, needle: st.mode === 'AUTO' ? autoA(st.rpm) : sportA(st.rpm), rz: st.mode === 'AUTO' ? [autoA(SHIFT), autoA(EA)] : [sportA(SHIFT), Math.min(sportA(E), 120)], pipes: pipes(st), osd: !!st.osd };
}
fs.writeFileSync(path.join(OUT, 'states.json'), JSON.stringify({ LIM, SHIFT, ST, LIM_ON, E, T, K, CX, CY, RO, RI, states: info }, null, 1));
console.log('wrote', only ? only.length : Object.keys(STATES).length, 'states; shift', SHIFT, 'stages', ST.join(' '), 'E', E);
