// LfaV10Nurburgring compact layout (COMPACT-BOX.md): 1200 x 540 local units, a re-layout and never the big dash shrunk.
// The ring keeps its white face, numerals, needle and red sector; the gear stands alone in the black disc; the speed
// goes to the right of the ring, lap and stopwatch to the left. Board tooling on D:, not repo code.
import fs from 'node:fs';
import path from 'node:path';
const OUT = process.argv[2] || 'D:/FH6/dashes/lfa_v10_nurburgring/boards/v4/compact/tft';
const W = 1200, H = 540, RO = 262, KR = RO / 270, RI = 227 * KR, RF = RI, RD = 140, RN = +(process.env.NR || 172), BT0 = RF - 13.5, BT1 = RF - 0.8;
const LIM = 8700, SHIFT = Math.round(0.97 * LIM), ST = [0.75, 0.85, 0.93].map(k => Math.round(k * SHIFT));
const E = Math.ceil(1.1 * LIM / 1000) * 1000, T = 8000, K = T / 2, KEY_RPM = 9500, KEY_DEG = 7;
const BATH_INK = process.env.BATH || 'black';      // as gen_v4.mjs: black with a white edge as on the real car, or lit white
const NUM = { font: 'heavy', cap: +(process.env.NC || 55) };   // the 10 stands in the condensed cut, so all numerals keep one height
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
const autoA = rpm => -180 + 300 * rpm / E;

// ---- levels ------------------------------------------------------------------
const PALE = [176, 206, 255];                      // the meter's blue-white lettering
// The shared Face light (common/face_light.rs, Lead · Design 2026-12-22): Dim is sqrt(real x dark), Dark is 0.195 for print
const STILL_DARK = 0.195, dimOf = v => Math.sqrt(v * STILL_DARK);
const FACE = { real: 0.72, dim: dimOf(0.72), dark: 0.012 };
const PRINT = { real: 0.60, dim: dimOf(0.60), dark: STILL_DARK };
const C = {
  live: '#EAF2FF', gear: '#FFFFFF', ink: '#0B0C10', half: '#6482BE', fine: '#5E6E94',
  needle: '#2F74F0', needleCore: '#8FBBFF', needleIn: '#0B1E6E',
  g1: '#26D366', g2: '#FFB21E', g3: '#FF4A1C', hot: '#FFF3E6', bath: '#C40408', bathHi: '#CE070A',
  redRest: '#D93A22', redLit: '#FF4524', edge: [70, 110, 190],
};
const stageCol = s => [null, C.g1, C.g2, C.g3, C.hot, C.hot][s];
const stageOf = (rpm, onLim) => onLim ? 5 : rpm >= SHIFT ? 4 : rpm >= ST[2] ? 3 : rpm >= ST[1] ? 2 : rpm >= ST[0] ? 1 : 0;

// ---- lettering: size by cap height, not by em ----------------------------------
const FONT = { cond: ['Saira Condensed', 800, 0.688, 0.55], heavy: ['Saira SemiCondensed', +(process.env.NW || 900), 0.688, 0.62], thin: ['Saira', 500, 0.688, 0.668], semi: ['Saira', 600, 0.688, 0.668], bold: ['Inter Tight', 700, 0.728, 0.66] };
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


const stops = (list) => list.map(([o, c, a]) => `<stop offset="${o}" stop-color="${c}"${a === undefined ? '' : ` stop-opacity="${a}"`}/>`).join('');
const DEFS = `<defs>${[2, 4, 7].map(s => `<filter id="b${s}" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="${s}"/></filter>`).join('')}
<radialGradient id="discBlue" cx="0" cy="0" r="${RD}" gradientUnits="userSpaceOnUse">${stops([[0, '#000'], [0.86, '#000'], [0.925, '#0E1C3E'], [0.97, '#2F539C'], [1, '#7FA6EE']])}</radialGradient>
<radialGradient id="discRed" cx="0" cy="0" r="${RD}" gradientUnits="userSpaceOnUse">${stops([[0, '#000'], [0.84, '#000'], [0.92, '#360406'], [0.97, '#9A0A0C'], [1, '#FF1E14']])}</radialGradient>
<radialGradient id="bath" cx="0" cy="0" r="${RF}" gradientUnits="userSpaceOnUse">${stops([[RD / RF, '#CE070A'], [0.80, C.bath], [0.95, C.bathHi], [1, '#A80307']])}</radialGradient>
<radialGradient id="rzRest" cx="0" cy="0" r="${RF}" gradientUnits="userSpaceOnUse">${stops([[RD / RF, '#C25A4A'], [0.78, '#D5442E'], [0.90, C.redRest], [1, C.redRest]])}</radialGradient>
<radialGradient id="rzDark" cx="0" cy="0" r="${RF}" gradientUnits="userSpaceOnUse">${stops([[RD / RF, '#2A0805'], [1, '#48100A']])}</radialGradient>
<radialGradient id="rzLit" cx="0" cy="0" r="${RF}" gradientUnits="userSpaceOnUse">${stops([[RD / RF, '#FF9A84'], [0.78, '#FF5A36'], [0.90, C.redLit], [1, C.redLit]])}</radialGradient>
<radialGradient id="autoGlow" cx="0" cy="0" r="${RF}" gradientUnits="userSpaceOnUse">${stops([[0, '#01040B'], [0.60, '#02070F'], [0.68, '#10293D'], [0.76, '#2C4F6B'], [0.86, '#315676'], [1, '#345F7C']])}</radialGradient>
<radialGradient id="autoRed" cx="0" cy="0" r="${RF}" gradientUnits="userSpaceOnUse">${stops([[0.52, '#B01418', 0], [0.66, '#B81C1A', 0.5], [0.82, '#C8201C', 0.9], [1, '#D02A20', 1]])}</radialGradient></defs>`;
function face(st) {
  const { rpm, stage } = st, auto = st.mode === 'AUTO', fl = st.face || 'real', dark = fl === 'dark' && !auto, bath = stage >= 4 && !auto, A = auto ? autoA : sportA, end = auto ? 120 : Math.min(sportA(E), 120);
  let s = `<circle r="${f(RF)}" fill="${bath ? 'url(#bath)' : auto ? 'url(#autoGlow)' : atLum([240, 246, 255], FACE[fl])}"/>`;
  const rz0 = A(SHIFT), rz1 = end;
  if (!bath) {
    if (stage >= 3) s += `<path d="${sector(RD, RF, rz0, rz1)}" fill="${C.redLit}" opacity="0.55" filter="url(#b7)"/>`;
    s += auto ? `<path d="${sector(110, RF, rz0, rz1)}" fill="url(#autoRed)" opacity="${stage >= 3 ? 1 : 0.7}"/>` : `<path d="${sector(RD, RF, rz0, rz1)}" fill="url(#${stage >= 3 ? 'rzLit' : dark ? 'rzDark' : 'rzRest'})"/>`;
  }
  if (stage >= 1 && stage <= 3) { const p = sector(BT0, BT1, A(ST[0]), A(rpm)); s += `<path d="${p}" fill="${stageCol(stage)}" opacity="0.6" filter="url(#b4)"/><path d="${p}" fill="${stageCol(stage)}"/>`; }
  if (stage === 5) {
    const kc = A(KEY_RPM), kh = KEY_DEG / 2, p = sector(BT0, BT1, rz0 + 0.6, rz1 - 0.6);
    s += `<path d="${p}" fill="#FFF" opacity="0.6" filter="url(#b4)"/><path d="${p}" fill="#FFF"/>`;
    if (!st.strobeOn) s += `<path d="${sector(BT0, BT1, kc - kh, kc + kh)}" fill="#2A0806"/>`;
  }
  const cap = dark ? 58 : NUM.cap;   // Dark's numerals may not be brighter, so they are larger
  const ink = auto ? atLum([236, 243, 255], WHITE[fl]) : bath && BATH_INK === 'white' ? '#FFF4EC' : dark && !bath ? atLum(PALE, STILL_DARK) : C.ink, edge = bath && BATH_INK !== 'white', half = dark ? atLum(PALE, 0.12) : C.half;
  const seg = (a, r0, r1, w, col, cap = '') => { const [x0, y0] = P(r0, a), [x1, y1] = P(r1, a); return `<path d="M${f(x0)} ${f(y0)}L${f(x1)} ${f(y1)}" stroke="${col}" stroke-width="${w}"${cap}/>`; }, ROUND = ' stroke-linecap="round"';
  for (let r = 500; r < E; r += 1000) if (auto || r >= K || r % 2000 === 1000) s += seg(A(r), RF - 6, RF - 19, 3, bath ? '#2A0204' : auto ? '#9FB4CC' : half);
  if (!auto) for (const r of [1000, 3000]) s += seg(A(r), RF - 6, RF - 19, 3, bath ? '#2A0204' : half);
  for (const n of auto ? [0, 2, 4, 6, 8, 10] : [0, 2, 4, 5, 6, 7, 8, 9, 10]) {
    const a = A(n * 1000); if (a > 120.01) continue;
    if (edge) s += seg(a, RF - 0.6, RF - 15, 13, '#FFF3EE', ROUND);
    s += seg(a, RF - 0.6, RF - 15, 5, ink);
    const [x, y] = P(RN, a), red = !bath && !auto && !dark && a > rz0 - 6;
    if (red) s += text(n, x, y, cap, { col: '#FFF1EC', font: n === 10 ? 'cond' : NUM.font, halo: 8, haloCol: '#FFF1EC', op: 0.75, filter: 'b2' });
    s += text(n, x, y, cap, { col: ink, font: n === 10 ? 'cond' : NUM.font, halo: edge ? 15 : 0, haloCol: '#FFF3EE' });
  }
  if (stage < 5) s += seg(A(LIM), RF - 0.6, BT0 - 1, 5, bath ? '#FFE9E2' : '#7A0D0A');
  const rim = 0.37, kd = fl === 'real' ? 1 : (fl === 'dim' ? dimOf(rim) : STILL_DARK) / rim;
  if (!auto) s += `<circle r="${RD}" fill="#000"/><circle r="${RD}" fill="url(#${bath ? 'discRed' : 'discBlue'})"${bath || kd === 1 ? '' : ` opacity="${f(Math.pow(kd, 1 / 2.2))}"`}/>`;
  // needle, only where the gear leaves room
  const a = A(rpm), tip = RF - 14, r0 = 104, c = auto ? ['#FF7A2A', '#FFD08A', '#7A0F0A'] : [C.needle, C.needleCore, C.needleIn], w = [3, 6.4, 1.4];
  const poly = k => `M${f(-w[0] * k)} ${-r0}L${f(-w[1] * k)} ${-RD}L${f(-w[2] * k)} ${f(-tip)}L${f(w[2] * k)} ${f(-tip)}L${f(w[1] * k)} ${-RD}L${f(w[0] * k)} ${-r0}Z`;
  s += `<linearGradient id="nd" x1="0" y1="${-r0}" x2="0" y2="${f(-tip)}" gradientUnits="userSpaceOnUse">${stops([[0, c[2], 0], [0.25, c[0], 1], [1, c[0], 1]])}</linearGradient><g transform="rotate(${f(a)})"><path d="${poly(1.4)}" fill="url(#nd)" opacity="0.5" filter="url(#b4)"/><path d="${poly(1)}" fill="url(#nd)"/><path d="M-1.6 ${-r0 - 22}L-2 ${-RD}L0 ${f(-tip)}L2 ${-RD}L1.6 ${-r0 - 22}Z" fill="${c[1]}" opacity="0.8"/></g>`;
  if (st.gearPulse) s += text(st.gear, 0, 0, 170, { col: C.redLit, font: 'bold', op: 0.55, filter: 'b7' });
  return s + text(st.gear === 11 ? 'N' : st.gear === 0 ? 'R' : st.gear, 0, 0, 170, { col: C.gear, font: 'bold' });
}
function pump(x, y, k, on) {  // the solid pump of gen_v4.mjs, without the arrow
  return `<g transform="translate(${x} ${y}) scale(${k})"><path fill-rule="evenodd" d="M-9.6 13V-11.4a3 3 0 0 1 3 -3H4.4a3 3 0 0 1 3 3V13Z M-5.8 -10.4H3.6V-3.4H-5.8Z" fill="${on}"/><path d="M-11.6 13.2H9.4V16.2H-11.6Z" fill="${on}"/><path d="M7.4 1.6H9.6a2.6 2.6 0 0 1 2.6 2.6V9.4a2.6 2.6 0 0 0 5.2 0V-4.6L12.6 -11.6" fill="none" stroke="${on}" stroke-width="2.7" stroke-linejoin="round"/><path d="M10.4 -9.2L15.8 -4.4V0.4L12 -2.6Z" fill="${on}"/></g>`;
}
function frame(st) {
  const pr = atLum(st.mode === 'AUTO' ? [236, 243, 255] : PALE, PRINT[st.face || 'real']);
  let s = `<rect width="${W}" height="${H}" rx="80" fill="#000"/><g transform="translate(${W / 2} ${H / 2})">` + face(st);
  s += digits(st.mph, 433, -18, 104, { col: C.gear, font: 'semi', cell: 0.94 }) + text('MPH', 433, 74, 42, { col: pr, font: 'semi' });
  s += text(st.free ? 'AVG' : 'LAP', -574, -40, 42, { col: pr, font: 'semi', anchor: 'start' }) + digits(st.free ? st.avg : st.lap, -444, -40, 46, { col: C.gear, font: 'semi', anchor: 'start' });
  s += st.free ? digits(st.trip, -582, 34, 46, { col: C.gear, font: 'semi', cell: 0.96, anchor: 'start' }) + text('mi', -424, 36, 42, { col: pr, font: 'semi', anchor: 'start' })
    : digits(st.lapTxt, -582, 34, 46, { col: C.gear, font: 'semi', cell: 0.96, anchor: 'start' });
  if (st.fuel < 0.15) s += pump(-545, -216, 1.5, '#FFB21E');
  return `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${DEFS}${s}</g></svg>`;
}
const LIT_PIPES = process.env.PIPES === 'lit', WHITE = { real: 0.72, dim: dimOf(0.72), dark: STILL_DARK };   // as gen_v4.mjs
function restL(st) {
  const lo = st.face === 'dark' ? 0.10 : 0.19; if (!LIT_PIPES) return lo;
  const k = Math.min(1, Math.max(0, (st.rpm / SHIFT - 0.60) / 0.15)); return WHITE[st.face || 'real'] * (1 - k) + lo * k;
}
const pipesFn = function pipes(st) {
  const auto = st.mode === 'AUTO', S = st.stage, dark = st.face === 'dark', endA = auto ? 120 : 60, out = [];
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
};
const mk = o => { const st = { lap: '2', lapTxt: '1:12.48', free: false, avg: '61', trip: '42.6', fuel: 0.62, mode: 'SPORT', ...o }; st.stage = stageOf(st.rpm, !!st.onLim); return st; };
const STATES = {
  c_01_idle: mk({ rpm: 900, gear: 11, mph: 0, free: true, avg: '58' }),
  c_02_cruise: mk({ rpm: 5200, gear: 4, mph: 118 }),
  c_s2_stage2: mk({ rpm: 7400, gear: 4, mph: 151, lapTxt: '1:20.81' }),
  c_s4_shift: mk({ rpm: 8460, gear: 4, mph: 166, lapTxt: '1:21.44' }),
  c_s5_limiter_on: mk({ rpm: 8680, gear: 4, mph: 168, onLim: true, strobeOn: true, gearPulse: true, lapTxt: '1:21.60' }),
  c_s5b_limiter_off: mk({ rpm: 8680, gear: 4, mph: 168, onLim: true, strobeOn: false, gearPulse: true, lapTxt: '1:21.60' }),
  c_dark_rest: mk({ rpm: 6000, gear: 4, mph: 131, lapTxt: '1:20.02', face: 'dark' }),
  c_auto: mk({ mode: 'AUTO', free: true, rpm: 5200, gear: 4, mph: 118, fuel: 0.12 }),
};
fs.mkdirSync(OUT, { recursive: true });
const info = {};
for (const [k, st] of Object.entries(STATES)) { fs.writeFileSync(path.join(OUT, `${k}.svg`), frame(st)); info[k] = { stage: st.stage, face: st.face || 'real', pipes: pipesFn(st) }; }
fs.writeFileSync(path.join(OUT, 'states.json'), JSON.stringify({ W, H, RO, KR, RI, states: info }, null, 1));
console.log('wrote', Object.keys(STATES).length, 'compact states');
