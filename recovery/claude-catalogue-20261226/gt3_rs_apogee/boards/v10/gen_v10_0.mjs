// Gt3RsApogee board v10 generator: the newest GT3 RS you can get with the Manthey Kit = the 992.1 GT3 RS (RESEARCH
// section 12; TJX 2026-12-15 "the one you can get with a mantai kit thats the dash i want"). Analogue rev counter with
// the Racing Yellow numeral ring (TJX photo 12) between two angled 7-inch screens: left the car page (the RS's
// aerodynamics page, made a tyre page) and fuel, right the G-Force page and power. Base: board v8.3 (R0 pass).
// Scratch tool on D: (not repo code). node gen_v10.mjs OUTDIR ; then visual-review render-svg.
import fs from 'node:fs';
const OUT = process.argv[2];
const CX = 1920, CY = 1800;
// The game's GT3 RS (ordinal 3781): limit 9,000 (K4), shift 0.97 = 8,730 (REV-LIMITER-SPEC 5.2), scale 0-10 (K3).
const LIM = 9000, SHIFT = 8730, TOP = 10000;
const ST1 = 0.75 * SHIFT, ST2 = 0.85 * SHIFT, ST3 = 0.93 * SHIFT;
const SWEEP0 = 1250;
const phi = rpm => 24 * (Math.min(Math.max(rpm, 0), TOP) / 1000 - 5);   // 992.1 RS face: 5 at 12 o'clock, 24° per 1,000
const f = n => n.toFixed(1);
const P = (r, d, cx = CX, cy = CY) => { const a = d * Math.PI / 180; return [cx + r * Math.sin(a), cy - r * Math.cos(a)]; };
const arc = (r, d0, d1, cx = CX, cy = CY) => { const [x0, y0] = P(r, d0, cx, cy), [x1, y1] = P(r, d1, cx, cy); return `M${f(x0)} ${f(y0)}A${r} ${r} 0 ${(d1 - d0) > 180 ? 1 : 0} 1 ${f(x1)} ${f(y1)}`; };
const seg = (r0, r1, d, cx = CX, cy = CY) => { const [a, b] = P(r0, d, cx, cy), [c, e] = P(r1, d, cx, cy); return `M${f(a)} ${f(b)}L${f(c)} ${f(e)}`; };
const ann = (r0, r1) => `M${CX - r1} ${CY}a${r1} ${r1} 0 1 0 ${2 * r1} 0a${r1} ${r1} 0 1 0 ${-2 * r1} 0ZM${CX - r0} ${CY}a${r0} ${r0} 0 1 1 ${2 * r0} 0a${r0} ${r0} 0 1 1 ${-2 * r0} 0Z`;
const TW = 'Titillium Web';
const T = (txt, size, col, x, y, o = {}) =>
  `<text x="${f(x)}" y="${f(y)}" font-family="${TW}" font-weight="${o.w || 600}" font-size="${size}" fill="${col}" text-anchor="${o.anchor || 'middle'}" dominant-baseline="central"${o.italic ? ' font-style="italic"' : ''}${o.stroke ? ` stroke="${o.stroke}" stroke-width="${o.sw || 2}" stroke-linejoin="round"` : ''}>${txt}</text>`;
const C = {
  ink: '#F4F3F1', live: '#E6E7EA', print: '#777A7F', dim: '#4E5156', rim: '#3A3C41', rimW: '#4E5156',
  yel: '#F2D31B', mustard: '#8C7A17', yelPrint: '#C9A93A', yelHot: '#FFF3CF', amber: '#FF8A3C',
  red: '#C0213A', shiftRed: '#FF3B4E', redOff: '#2A0810', green: '#3FD58A', blue: '#4F8CFF', navy: '#060912',
};
const DEFS = `<defs>
<radialGradient id="hub" cx="0.38" cy="0.32" r="0.75"><stop offset="0" stop-color="#8E9196"/><stop offset="0.45" stop-color="#55585D"/><stop offset="1" stop-color="#1E2023"/></radialGradient>
<linearGradient id="bezel" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2E3034"/><stop offset="0.45" stop-color="#0C0D0F"/><stop offset="1" stop-color="#1C1D20"/></linearGradient>
<linearGradient id="pillar" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#0A0B0D"/><stop offset="0.5" stop-color="#111215"/><stop offset="1" stop-color="#0A0B0D"/></linearGradient>
<radialGradient id="ground" cx="0.5" cy="0.45" r="0.7"><stop offset="0" stop-color="#0B1322"/><stop offset="1" stop-color="#04070D"/></radialGradient>
<clipPath id="face"><circle cx="${CX}" cy="${CY}" r="148"/></clipPath></defs>`;

// --- housing: the pillar the rev counter stands on, and the two screen glasses (drawn flat, skewed by the group) ---
const SCR = { L: [760, 1600], R: [2240, 3080] }, SY0 = 1572, SY1 = 2028;
const pillar = () => `<rect x="1636" y="1556" width="568" height="500" rx="8" fill="url(#pillar)" stroke="#1B1C20" stroke-width="2"/>`;
const screen = k => { const [x0, x1] = SCR[k]; return `<rect x="${x0}" y="${SY0}" width="${x1 - x0}" height="${SY1 - SY0}" rx="10" fill="url(#ground)" stroke="#2A2E36" stroke-width="2"/>`; };

// --- the analogue rev counter, Racing Yellow numeral ring ---
// The rev limiter is built into the counter's own yellow tick track (board v8.3, Lead · Design pass): the track lights
// from stage 1 (0.75 × shift), turns amber from stage 3 (0.93), and everything goes white-hot at the shift; the
// shift→limit sector is dim red from stage 3, red with an ink core at the shift (S5: the core lifts toward ink), long
// white-hot ticks on the limiter's on phase and red-dark on the off phase. Nothing else changes on the limiter.
function dial(s) {
  const cue = s.rpm >= SHIFT || s.limiter;
  let g = `<path d="${ann(252, 268)}" fill="url(#bezel)" fill-rule="evenodd"/>`;
  g += `<circle cx="${CX}" cy="${CY}" r="267" fill="none" stroke="#3E4146" stroke-width="1.5"/><circle cx="${CX}" cy="${CY}" r="251" fill="#030303"/>`;
  // the Racing Yellow ring: mustard at rest (static cap 0.20), lit RS yellow from 1,250 rpm to the revs (departure D11)
  const R = 180, W = 60;
  g += `<circle cx="${CX}" cy="${CY}" r="${R}" fill="none" stroke="${C.mustard}" stroke-width="${W}"/>`;
  if (s.rpm > SWEEP0) g += `<path d="${arc(R, phi(SWEEP0), phi(Math.min(s.rpm, LIM)))}" fill="none" stroke="${C.yel}" stroke-width="${W}"/>`;
  for (let k = 0; k <= 10; k++) {
    const [x, y] = P(R, phi(k * 1000));
    g += T(k, k === 10 ? 48 : 58, '#000', x, y, { w: 900, stroke: '#000', sw: 2.5 });
    if (k < 10) { const [hx, hy] = P(R, phi(k * 1000 + 500)); g += `<circle cx="${f(hx)}" cy="${f(hy)}" r="5" fill="#000"/>`; }
  }
  g += `<circle cx="${CX}" cy="${CY}" r="148" fill="#020202"/>`;
  // tick track outside the ring
  let print = '', lit = '', hot = '', sector = '', redPrint = '', maj = '', majLit = '';
  for (let rpm = 0; rpm <= TOP; rpm += 100) {
    const d = phi(rpm);
    if (rpm % 1000 === 0) { if (s.rpm >= rpm && s.rpm > SWEEP0) majLit += seg(214, 250, d); else maj += seg(214, 250, d); continue; }
    const r0 = rpm % 500 === 0 ? 222 : 230;
    if (rpm > LIM) { redPrint += seg(r0, 248, d); continue; }
    if (rpm > SHIFT) { sector += seg(226, 248, d); continue; }
    if (rpm >= ST1 && rpm <= s.rpm) { if (rpm >= ST3) hot += seg(226, 248, d); else lit += seg(226, 248, d); }
    else print += seg(r0, 248, d);
  }
  g += `<path d="${arc(249, phi(LIM), phi(TOP))}" stroke="${C.red}" stroke-opacity="0.55" stroke-width="6" fill="none"/>`;
  g += `<path d="${redPrint}" stroke="${C.red}" stroke-opacity="0.55" stroke-width="3"/>`;
  g += `<path d="${print}" stroke="${C.yelPrint}" stroke-opacity="0.42" stroke-width="3"/>`;
  if (lit) g += `<path d="${lit}" stroke="${cue ? C.yelHot : C.yel}" stroke-width="4"/>`;
  if (hot) g += `<path d="${hot}" stroke="${cue ? C.yelHot : C.amber}" stroke-width="4.2"/>`;
  if (s.limiter && !s.off) g += `<path d="${sector.replace(/M/g, 'M')}" stroke="${C.yelHot}" stroke-width="7"/><path d="${arc(212, phi(SHIFT), phi(LIM))}" stroke="${C.yelHot}" stroke-width="6" fill="none"/>`;
  else if (s.limiter) g += `<path d="${sector}" stroke="${C.redOff}" stroke-width="5"/>`;
  else if (s.rpm >= SHIFT) g += `<path d="${sector}" stroke="${C.shiftRed}" stroke-width="7"/><path d="${sector}" stroke="#FFE2E5" stroke-width="2.4"/>`;
  else if (s.rpm >= ST3) g += `<path d="${sector}" stroke="${C.red}" stroke-opacity="0.8" stroke-width="4"/>`;
  else g += `<path d="${sector}" stroke="${C.red}" stroke-opacity="0.45" stroke-width="3"/>`;
  g += `<path d="${maj}" stroke="#74777C" stroke-width="11"/><path d="${majLit}" stroke="#ECEDEF" stroke-width="11"/>`;
  g += `<path d="${seg(253, 267, 0)}" stroke="${cue ? C.yelHot : C.yelPrint}" stroke-opacity="${cue ? 1 : 0.5}" stroke-width="7"/>`;
  g += T('1/min × 1000', 34, C.print, CX, CY + 228, { w: 800 });
  // face: the GT3 RS script (GT3 solid, RS outlined; Titillium stands in, D12) and the digital window
  g += T('GT3', 54, C.print, CX - 40, CY - 74, { italic: true, w: 800 }) + T('RS', 54, C.print, CX + 52, CY - 74, { italic: true, w: 800 }) + T('RS', 54, 'none', CX + 52, CY - 74, { italic: true, w: 800, stroke: '#020202', sw: 1.6 });
  g += `<g clip-path="url(#face)"><rect x="${CX - 150}" y="${CY + 22}" width="300" height="130" fill="${C.navy}"/><rect x="${CX - 150}" y="${CY + 22}" width="300" height="2" fill="#1A2034"/></g>`;
  g += T(s.speed, 64, C.live, CX - 52, CY + 66, { w: 600 }) + T('km/h', 34, C.print, CX - 52, CY + 110, { w: 700 });
  g += T(s.gear, 108, C.ink, CX + 62, CY + 80, { w: 700 });
  if (cue) g += `<rect x="${CX + 32}" y="${CY + 132}" width="60" height="8" rx="3" fill="${C.yel}"/>`;
  // needle (white, as TJX's close-up) and the hub
  const d = phi(s.rpm), [tx, ty] = P(246, d), [bx, by] = P(-44, d), [l1x, l1y] = P(7, d - 90), [l2x, l2y] = P(7, d + 90);
  g += `<path d="M${f(bx + l1x - CX)} ${f(by + l1y - CY)}L${f(tx)} ${f(ty)}L${f(bx + l2x - CX)} ${f(by + l2y - CY)}Z" fill="${C.ink}"/>`;
  g += `<circle cx="${CX}" cy="${CY}" r="27" fill="#0B0B0C"/><circle cx="${CX}" cy="${CY}" r="23" fill="url(#hub)"/>`;
  return g;
}

// --- screen pages (round dials, as the 992.1 RS screens draw them) ---
const DR = 185;
const D = { fuel: [975, 1800], car: [1385, 1800], g: [2455, 1800], power: [2865, 1800] };
const rim = (cx, cy) => `<circle cx="${cx}" cy="${cy}" r="${DR}" fill="#000" stroke="${C.rim}" stroke-width="3"/>`;
// the car page (the RS's "Aerodynamics" page with the car, made a tyre page: the game sends no aero setting, D13)
function carDial(s) {
  const [cx, cy] = D.car, tr = DR - 18;
  let o = rim(cx, cy);
  o += `<path d="${arc(tr, 45, 135, cx, cy)}" fill="none" stroke="#1A1B1E" stroke-width="10"/><path d="${arc(tr, 225, 315, cx, cy)}" fill="none" stroke="#1A1B1E" stroke-width="10"/>`;
  if (s.thr > 0.01) o += `<path d="${arc(tr, 135 - 90 * s.thr, 135, cx, cy)}" fill="none" stroke="${C.yel}" stroke-width="10"/>`;
  if (s.brk > 0.01) o += `<path d="${arc(tr, 225, 225 + 90 * s.brk, cx, cy)}" fill="none" stroke="${C.shiftRed}" stroke-width="10"/>`;
  o += `<path d="M${cx - 22} ${cy - 56}Q${cx} ${cy - 68} ${cx + 22} ${cy - 56}L${cx + 28} ${cy + 38}Q${cx} ${cy + 54} ${cx - 28} ${cy + 38}Z" fill="none" stroke="${C.print}" stroke-width="3"/>`;
  const tc = t => t >= 110 ? C.shiftRed : t >= 100 ? C.amber : t >= 75 ? C.green : C.blue;
  [[-1, -1, 0], [1, -1, 1], [-1, 1, 2], [1, 1, 3]].forEach(([sx, sy, i]) => {
    const x = cx + sx * 38, y = cy + sy * 34 - 8;
    o += `<rect x="${x - 6}" y="${y - 15}" width="12" height="30" rx="3" fill="${tc(s.tyre[i])}"/>` + T(s.tyre[i], 34, C.ink, cx + sx * 98, y, { w: 700 });
  });
  o += T('Tyres °C', 42, C.print, cx, cy - 112, { w: 700 }) + T('BRK', 44, C.print, cx - 50, cy + 124, { w: 700 }) + T('THR', 44, C.print, cx + 50, cy + 124, { w: 700 });
  return o;
}
function gDial(s) {
  const [cx, cy] = D.g;
  let o = rim(cx, cy);
  [55, 110].forEach(rr => { o += `<circle cx="${cx}" cy="${cy}" r="${rr}" fill="none" stroke="#2E3034" stroke-width="2"/>`; });
  o += `<path d="M${cx - 140} ${cy}H${cx + 140}M${cx} ${cy - 130}V${cy + 130}" stroke="#2E3034" stroke-width="2"/>`;
  const [gx, gy] = s.g;
  o += T('G-Force', 44, C.print, cx, cy - 146, { w: 700 }) + T('1 g', 40, C.print, cx + 100, cy - 98, { w: 700, anchor: 'start' });
  o += `<circle cx="${f(cx + gx * 110)}" cy="${f(cy - gy * 110)}" r="13" fill="${C.yel}"/>`;
  o += T(`${Math.hypot(gx, gy).toFixed(1)} g`, 36, C.ink, cx - 70, cy + 146, { w: 700 }) + T(s.lap ? s.lap : '0:00.0', 36, C.ink, cx + 72, cy + 146, { w: 700 });
  return o;
}
function sideArc(key, label, val, frac, unit, slow) {
  const [cx, cy] = D[key];
  let o = rim(cx, cy) + `<path d="${arc(DR - 16, -120, 120, cx, cy)}" fill="none" stroke="#1E2023" stroke-width="10"/>`;
  const col = slow ? (frac < 0.15 ? C.amber : '#6E6220') : C.yel;
  if (frac > 0.02) o += `<path d="${arc(DR - 16, -120, -120 + 240 * Math.min(frac, 1), cx, cy)}" fill="none" stroke="${col}" stroke-width="10"/>`;
  o += T(val, 60, C.ink, cx, cy - 2, { w: 600 }) + (unit ? T(unit, 44, C.print, cx, cy + 54, { w: 700 }) : '') + T(label, 44, C.print, cx, cy - 70, { w: 700 });
  return o;
}

const PMAX = 386;   // the car's rated power (K4); in code from the car database
const S = {
  '01_idle': { thr: 0, brk: 0, rpm: 900, gear: 'N', speed: 0, tyre: [41, 41, 39, 40], fuel: 0.82, g: [0, 0], power: 4 },
  '02_mid_cruise': { thr: 0.45, brk: 0, rpm: 5200, gear: '4', speed: 118, tyre: [82, 84, 88, 90], fuel: 0.64, g: [0.3, 0.2], power: 210, lap: '0:48.2' },
  '03a_stage1': { thr: 1, brk: 0, rpm: 6800, gear: '5', speed: 132, tyre: [88, 90, 94, 96], fuel: 0.63, g: [0.1, 0.5], power: 320, lap: '0:59.8' },
  '03b_stage2': { thr: 1, brk: 0, rpm: 7700, gear: '5', speed: 141, tyre: [90, 92, 96, 98], fuel: 0.63, g: [0.1, 0.5], power: 360, lap: '1:01.4' },
  '03_build_up': { thr: 1, brk: 0, rpm: 8350, gear: '5', speed: 148, tyre: [91, 93, 97, 99], fuel: 0.63, g: [0.1, 0.45], power: 380, lap: '1:02.7' },
  '04_shift': { thr: 1, brk: 0, rpm: 8760, gear: '5', speed: 152, tyre: [92, 94, 98, 101], fuel: 0.63, g: [0.05, 0.45], power: 386, lap: '1:03.9' },
  '05_limiter': { thr: 1, brk: 0, rpm: 9000, gear: '5', speed: 154, limiter: true, tyre: [92, 94, 99, 102], fuel: 0.63, g: [0, 0.3], power: 380, lap: '1:04.4' },
  '05b_limiter_off': { thr: 1, brk: 0, rpm: 9000, gear: '5', speed: 154, limiter: true, off: true, tyre: [92, 94, 99, 102], fuel: 0.63, g: [0, 0.3], power: 380, lap: '1:04.5' },
  '06_drift_braking': { thr: 0.2, brk: 0.75, rpm: 7100, gear: '3', speed: 74, tyre: [98, 112, 104, 118], fuel: 0.12, g: [-0.9, -0.8], power: 120, lap: '1:21.5' },
};
fs.mkdirSync(OUT, { recursive: true });
for (const [k, s] of Object.entries(S)) {
  const left = screen('L') + sideArc('fuel', 'Fuel %', `${Math.round(s.fuel * 100)}`, s.fuel, '', true) + carDial(s);
  const right = screen('R') + gDial(s) + sideArc('power', 'Power', `${s.power}`, s.power / PMAX, 'kW', false);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><rect width="3840" height="2160" fill="#000"/>${DEFS}`
    + `<g transform="translate(1600 0) skewY(-3.3) translate(-1600 0)">${left}</g><g transform="translate(2240 0) skewY(3.3) translate(-2240 0)">${right}</g>`
    + pillar() + dial(s) + '</svg>';
  fs.writeFileSync(`${OUT}/${k}.svg`, svg);
}
console.log('ok');
