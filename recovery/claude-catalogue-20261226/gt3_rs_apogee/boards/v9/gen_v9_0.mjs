// Gt3RsApogee board v9 generator: the 992.2 fully digital curved cluster (TJX 2026-12-15: "i want all").
// Three versions of one dash: rs26 (2026 GT3 RS, yellow tach ring), std26 (2026 992.2), my27 (2027 992.2).
// Scratch tool on D: (not repo code). node gen_v9.mjs OUTDIR ; then visual-review render-svg.
import fs from 'node:fs';
const OUT = process.argv[2];
const CX = 1920, CY = 1800;
const LIM = 8700, SHIFT = 8439, TOP = 9000;            // the game's GT3 RS (ordinal 3781)
const ST1 = 0.75 * SHIFT, ST3 = 0.93 * SHIFT;
const A0 = -130, A1 = 130;                             // 0 at about 7 o'clock, TOP at about 5 o'clock
const ang = rpm => A0 + (A1 - A0) * Math.min(Math.max(rpm, 0), TOP) / TOP;
const f = n => n.toFixed(1);
const P = (cx, cy, r, d) => { const a = d * Math.PI / 180; return [cx + r * Math.sin(a), cy - r * Math.cos(a)]; };
const arc = (cx, cy, r, d0, d1) => { const [x0, y0] = P(cx, cy, r, d0), [x1, y1] = P(cx, cy, r, d1); return `M${f(x0)} ${f(y0)}A${r} ${r} 0 ${(d1 - d0) > 180 ? 1 : 0} 1 ${f(x1)} ${f(y1)}`; };
const seg = (cx, cy, r0, r1, d) => { const [a, b] = P(cx, cy, r0, d), [c, e] = P(cx, cy, r1, d); return `M${f(a)} ${f(b)}L${f(c)} ${f(e)}`; };
const T = (txt, size, col, x, y, o = {}) =>
  `<text x="${f(x)}" y="${f(y)}" font-family="${o.fam || TW}" font-weight="${o.w || 600}" font-size="${size}" fill="${col}" text-anchor="${o.anchor || 'middle'}" dominant-baseline="central"${o.italic ? ' font-style="italic"' : ''}${o.op ? ` opacity="${o.op}"` : ''}${o.ls ? ` letter-spacing="${o.ls}"` : ''}>${txt}</text>`;
const TW = 'Titillium Web';
const C = {
  ink: '#F4F3F1', grey: '#8A8D92', dim: '#55585D', rim: '#3A3C41', rimW: '#C9CACD',
  yel: '#F2D31B', yelDim: '#4A3F0E', yelHot: '#FFF0A0', amber: '#FF8A3C', red: '#E0233A', redDim: '#4A0E16', limRed: '#FF3B4E',
  green: '#3FD58A', blue: '#4F8CFF',
};
const DEFS = `<defs>
<radialGradient id="hub" cx="0.4" cy="0.35" r="0.7"><stop offset="0" stop-color="#F2F3F5"/><stop offset="0.5" stop-color="#9DA1A8"/><stop offset="1" stop-color="#3A3C40"/></radialGradient>
<linearGradient id="glass" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.05"/><stop offset="0.18" stop-color="#FFFFFF" stop-opacity="0"/><stop offset="1" stop-color="#FFFFFF" stop-opacity="0"/></linearGradient>
<linearGradient id="hood" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#121214"/><stop offset="1" stop-color="#060607"/></linearGradient>
</defs>`;

// Dial centres: the tach in the middle, two inner dials, two outer dials (the 992.2 five-dial row).
const D = { L2: [CX - 935, CY + 30, 165], L1: [CX - 525, CY + 10, 205], R1: [CX + 525, CY + 10, 205], R2: [CX + 935, CY + 30, 165] };
const TR = 252;                                         // tach outer radius

// --- the curved screen under its hood: black glass, the top edge follows the hood's arch ---
function screen() {
  const x0 = 700, x1 = 3140, y0 = 1490, y1 = 2118;
  const top = `M${x0} ${y0 + 70}Q${CX} ${y0 - 40} ${x1} ${y0 + 70}`;
  return `<path d="M${x0 - 60} ${y0 + 40}Q${CX} ${y0 - 120} ${x1 + 60} ${y0 + 40}L${x1 + 60} ${y0 + 80}Q${CX} ${y0 - 70} ${x0 - 60} ${y0 + 80}Z" fill="url(#hood)"/>
<path d="${top}L${x1} ${y1 - 30}Q${x1} ${y1} ${x1 - 30} ${y1}L${x0 + 30} ${y1}Q${x0} ${y1} ${x0} ${y1 - 30}Z" fill="#000" stroke="#17181B" stroke-width="3"/>
<path d="${top}L${x1} ${y0 + 190}Q${CX} ${y0 + 80} ${x0} ${y0 + 190}Z" fill="url(#glass)"/>`;
}

// --- the live rev sweep shared by the three tachs: the rev limiter lives in the tach's own ring ---
// colour of the lit sweep by stage; the shift→limit sector is the only part the limiter changes.
function sweepColour(s, v) {
  if (s.rpm >= SHIFT) return v === 'rs26' ? C.yelHot : C.ink;
  if (s.rpm >= ST3) return C.amber;
  return v === 'rs26' ? C.yel : (s.rpm >= ST1 ? C.yel : '#B9BBBF');
}
// the shift→limit sector: dim red as the revs near it, red at shift, flashing on the limiter (on: bright, off: dark)
const sectorCol = s => s.limiter ? (s.off ? '#1A0508' : C.limRed) : s.rpm >= SHIFT ? C.red : '#7A1622';
function needle(cx, cy, r0, r1, d, w, col = C.ink) {
  const [tx, ty] = P(cx, cy, r1, d), [bx, by] = P(cx, cy, r0, d), n = (d + 90) * Math.PI / 180;
  const ox = Math.sin(n) * w / 2, oy = -Math.cos(n) * w / 2;
  return `<path d="M${f(bx + ox)} ${f(by + oy)}L${f(tx + ox * 0.3)} ${f(ty + oy * 0.3)}L${f(tx - ox * 0.3)} ${f(ty - oy * 0.3)}L${f(bx - ox)} ${f(by - oy)}Z" fill="${col}"/>`;
}
function gearSpeed(s, v, y) {
  const shiftCue = s.rpm >= SHIFT;
  const unit = 'km/h';
  if (v === 'std26') {
    return T(s.speed, 132, C.ink, CX, CY - 8, { w: 600 }) + T(unit, 34, C.grey, CX, CY + 62)
      + `<rect x="${CX - 46}" y="${CY - 175}" width="92" height="84" rx="14" fill="none" stroke="${shiftCue ? C.ink : C.dim}" stroke-width="${shiftCue ? 5 : 3}"/>`
      + T(s.gear, 66, shiftCue ? C.ink : '#D8D9DC', CX, CY - 133, { w: 700 });
  }
  const big = v === 'rs26';
  const gx = big ? CX - 78 : CX - 66, sx = big ? CX + 70 : CX + 58;
  const g = T(s.gear, big ? 118 : 96, C.ink, gx, y, { w: 700 });
  const bar = shiftCue ? `<rect x="${gx - 36}" y="${y + (big ? 62 : 52)}" width="72" height="9" rx="3" fill="${big ? C.yel : C.ink}"/>` : '';
  return g + bar + T(s.speed, big ? 82 : 64, C.ink, sx, y - 6, { w: 600 }) + T(unit, big ? 28 : 24, C.grey, sx, y + (big ? 46 : 36));
}

// rs26: the 2026 GT3 RS tach: a yellow ring with black numerals, the GT3 RS script, white needle.
function tachRS(s) {
  const d = ang(s.rpm), col = sweepColour(s, 'rs26'), R = 226, W = 50;
  let o = `<circle cx="${CX}" cy="${CY}" r="${TR + 10}" fill="none" stroke="${C.rim}" stroke-width="3"/>`;
  o += `<path d="${arc(CX, CY, R, A0, ang(LIM))}" fill="none" stroke="${C.yelDim}" stroke-width="${W}"/>`;
  o += `<path d="${arc(CX, CY, R, ang(LIM), A1)}" fill="none" stroke="${C.redDim}" stroke-width="${W}"/>`;
  if (s.rpm > 0) {
    const hi = Math.min(s.rpm, SHIFT);
    o += `<path d="${arc(CX, CY, R, A0, ang(hi))}" fill="none" stroke="${col}" stroke-width="${W}"/>`;
    if (s.rpm >= ST3) o += `<path d="${arc(CX, CY, R, ang(SHIFT) - 1, ang(LIM) + 1)}" fill="none" stroke="${sectorCol(s)}" stroke-width="${W + 10}"/>`;
  }
  for (let k = 0; k <= 9; k++) {
    const dd = ang(k * 1000), lit = s.rpm >= k * 1000 - 1;
    const [x, y] = P(CX, CY, R, dd);
    if (k > 0) o += T(k, 40, lit ? '#0A0A0A' : '#9C8A2A', x, y, { w: 700 });
    if (k < 9) { const [hx, hy] = P(CX, CY, R, ang(k * 1000 + 500)); o += `<circle cx="${f(hx)}" cy="${f(hy)}" r="4.5" fill="${s.rpm >= k * 1000 + 500 ? '#0A0A0A' : '#7D6E22'}"/>`; }
  }
  o += `<circle cx="${CX}" cy="${CY}" r="${R - W / 2 - 1}" fill="#020202"/>`;
  o += T('GT3 RS', 46, '#A9ABAF', CX, CY - 108, { italic: true, w: 700, ls: 1 });
  o += gearSpeed(s, 'rs26', CY + 105);
  o += needle(CX, CY, -34, R + 4, d, 12) + `<circle cx="${CX}" cy="${CY}" r="21" fill="url(#hub)"/>`;
  return o;
}

// std26: the 2026 992.2 tach: white rim, numerals inside, an outer pointer, speed in the middle, range bar under it.
function tachStd(s) {
  const d = ang(s.rpm), col = sweepColour(s, 'std26');
  let o = `<circle cx="${CX}" cy="${CY}" r="${TR}" fill="#000" stroke="${C.rimW}" stroke-width="4"/>`;
  o += `<circle cx="${CX}" cy="${CY}" r="150" fill="none" stroke="#4A4C51" stroke-width="3"/>`;
  for (let r = 0; r <= TOP; r += 250) {
    const major = r % 1000 === 0, mid = r % 500 === 0;
    o += `<path d="${seg(CX, CY, TR - (major ? 26 : mid ? 18 : 11), TR - 4, ang(r))}" stroke="${r >= LIM ? C.red : '#B9BBBF'}" stroke-width="${major ? 5 : 3}" opacity="${r <= s.rpm ? 1 : 0.55}"/>`;
  }
  o += `<path d="${arc(CX, CY, TR - 10, ang(LIM), A1)}" fill="none" stroke="${C.redDim}" stroke-width="14"/>`;
  if (s.rpm > 0) {
    o += `<path d="${arc(CX, CY, TR - 10, A0, ang(Math.min(s.rpm, SHIFT)))}" fill="none" stroke="${col}" stroke-width="14" opacity="${s.rpm >= SHIFT ? 1 : 0.8}"/>`;
    if (s.rpm >= ST3) o += `<path d="${arc(CX, CY, TR - 10, ang(SHIFT), ang(LIM))}" fill="none" stroke="${sectorCol(s)}" stroke-width="14"/>`;
  }
  for (let k = 0; k <= 9; k++) { const [x, y] = P(CX, CY, 200, ang(k * 1000)); o += T(k, 50, s.rpm >= k * 1000 - 1 ? C.ink : '#A9ABAF', x, y, { w: 600 }); }
  o += needle(CX, CY, 150, TR + 2, d, 12);
  o += gearSpeed(s, 'std26', 0);
  // the range bar under the tach (fuel): a short white arc and the range
  o += `<path d="${arc(CX, CY, TR + 26, 160, 200)}" fill="none" stroke="#2A2C30" stroke-width="8" stroke-linecap="round"/>`;
  o += `<path d="${arc(CX, CY, TR + 26, 160, 160 + 40 * s.fuel)}" fill="none" stroke="${s.fuel < 0.15 ? C.amber : '#D8D9DC'}" stroke-width="8" stroke-linecap="round"/>`;
  o += T(`${Math.round(s.fuel * 520)} km`, 30, C.grey, CX + 112, CY + TR + 30, { anchor: 'start' });
  return o;
}

// my27: the 2027 992.2 tach: ticks outside a white rim, numerals inside, the model script, red block, long needle.
function tach27(s) {
  const d = ang(s.rpm);
  let o = `<circle cx="${CX}" cy="${CY}" r="${TR - 22}" fill="#000" stroke="${C.rimW}" stroke-width="4"/>`;
  for (let r = 0; r <= TOP; r += (r >= 8200 && r < LIM ? 100 : 200)) {
    const major = r % 1000 === 0;
    const passed = r <= s.rpm;
    let c = r >= LIM ? C.redDim : (passed ? '#E6E7EA' : '#5E6166');
    if (passed && r < LIM) c = s.rpm >= SHIFT ? C.ink : s.rpm >= ST3 ? C.amber : s.rpm >= ST1 && r >= ST1 ? C.yel : '#E6E7EA';
    if (r >= SHIFT && r < LIM && s.rpm >= ST3) c = sectorCol(s);
    o += `<path d="${seg(CX, CY, TR - 18, TR + (major ? 16 : 6), ang(r))}" stroke="${c}" stroke-width="${major ? 6 : 4}"/>`;
  }
  o += `<path d="${arc(CX, CY, TR - 34, ang(LIM), A1)}" fill="none" stroke="${s.rpm >= SHIFT ? C.red : C.redDim}" stroke-width="20"/>`;
  for (let k = 0; k <= 9; k++) { const [x, y] = P(CX, CY, 186, ang(k * 1000)); o += T(k, 46, s.rpm >= k * 1000 - 1 ? C.ink : '#A9ABAF', x, y, { w: 600 }); }
  o += T('GT3 RS', 40, '#C9CACD', CX, CY - 92, { italic: true, w: 700, ls: 1 }) + T('1/min x 1000', 18, C.dim, CX, CY - 60);
  o += gearSpeed(s, 'my27', CY + 92);
  o += needle(CX, CY, -30, TR - 30, d, 11) + `<circle cx="${CX}" cy="${CY}" r="22" fill="url(#hub)"/>`;
  return o;
}

// --- side dials: speed with the car and its tyres (left inner), G-force (right inner), boost and power (outer) ---
function rim(v, cx, cy, r) {
  const stroke = v === 'rs26' ? C.rim : C.rimW;
  let o = `<circle cx="${cx}" cy="${cy}" r="${r}" fill="#000" stroke="${stroke}" stroke-width="${v === 'rs26' ? 3 : 3.5}"/>`;
  if (v === 'my27') for (let a = -130; a <= 130; a += 13) o += `<path d="${seg(cx, cy, r + 2, r + 10, a)}" stroke="#5E6166" stroke-width="3"/>`;
  return o;
}
function speedDial(s, v) {
  const [cx, cy, r] = D.L1, max = 320, da = v => -125 + 250 * Math.min(v, max) / max;
  let o = rim(v, cx, cy, r);
  for (let k = 0; k <= max; k += 20) {
    const major = k % 40 === 0;
    o += `<path d="${seg(cx, cy, r - (major ? 18 : 10), r - 4, da(k))}" stroke="#9A9CA0" stroke-width="${major ? 4 : 2.5}"/>`;
    if (major) { const [x, y] = P(cx, cy, r - 42, da(k)); o += T(k, 24, '#C9CACD', x, y); }
  }
  // the car from above with its four tyre temperatures (the RS's aero page, made a tyre page)
  const car = `M${cx - 22} ${cy - 58}Q${cx} ${cy - 70} ${cx + 22} ${cy - 58}L${cx + 28} ${cy + 40}Q${cx} ${cy + 56} ${cx - 28} ${cy + 40}Z`;
  o += `<path d="${car}" fill="none" stroke="#C9CACD" stroke-width="3"/>`;
  const tc = t => t >= 110 ? C.red : t >= 100 ? C.amber : t >= 75 ? C.green : C.blue;
  [[-1, -1, 0], [1, -1, 1], [-1, 1, 2], [1, 1, 3]].forEach(([sx, sy, i]) => {
    const x = cx + sx * 38, y = cy + sy * 36 - 8;
    o += `<rect x="${x - 6}" y="${y - 15}" width="12" height="30" rx="3" fill="${tc(s.tyre[i])}"/>`;
    o += T(`${s.tyre[i]}°`, 22, '#D8D9DC', cx + sx * 86, y, {});
  });
  o += T('Tyres', 24, C.grey, cx, cy - 102) + T(`${s.dist || '471.8'} km`, 22, C.dim, cx, cy + 112);
  o += needle(cx, cy, r - 58, r - 6, da(s.speed), 7);
  return o;
}
function gDial(s, v) {
  const [cx, cy, r] = D.R1;
  let o = rim(v, cx, cy, r);
  [60, 120].forEach(rr => { o += `<circle cx="${cx}" cy="${cy}" r="${rr}" fill="none" stroke="#2E3034" stroke-width="2"/>`; });
  o += `<path d="M${cx - 150} ${cy}H${cx + 150}M${cx} ${cy - 150}V${cy + 150}" stroke="#2E3034" stroke-width="2"/>`;
  const [gx, gy] = s.g || [0, 0];
  o += T('G-Force', 28, '#C9CACD', cx, cy - 172 + 10);
  o += T(Math.abs(gy).toFixed(1), 22, C.grey, cx, cy - 136) + T(Math.abs(gy).toFixed(1), 22, C.dim, cx, cy + 136);
  o += T(Math.abs(gx).toFixed(1), 22, C.grey, cx - 138, cy) + T(Math.abs(gx).toFixed(1), 22, C.grey, cx + 138, cy);
  o += `<circle cx="${f(cx + gx * 120)}" cy="${f(cy - gy * 120)}" r="13" fill="${v === 'rs26' ? C.yel : C.ink}"/>`;
  o += T(s.lap ? s.lap.time : '—', 26, '#D8D9DC', cx, cy + 172 - 6);
  return o;
}
function sideArc(s, v, key, label, val, frac, unit) {
  const [cx, cy, r] = D[key];
  let o = rim(v, cx, cy, r);
  o += `<path d="${arc(cx, cy, r - 16, -120, 120)}" fill="none" stroke="#1E2023" stroke-width="10"/>`;
  o += `<path d="${arc(cx, cy, r - 16, -120, -120 + 240 * Math.max(0.01, Math.min(frac, 1)))}" fill="none" stroke="${v === 'rs26' ? C.yel : '#D8D9DC'}" stroke-width="10"/>`;
  o += T(val, 56, C.ink, cx, cy - 4, { w: 600 }) + T(unit, 22, C.grey, cx, cy + 40) + T(label, 24, C.grey, cx, cy - 62);
  return o;
}

const S = {
  '01_idle': { rpm: 900, gear: 'N', speed: 0, tyre: [41, 41, 39, 40], fuel: 0.82, g: [0, 0], boost: 0, power: 4 },
  '02_mid_cruise': { rpm: 5200, gear: '4', speed: 118, tyre: [82, 84, 88, 90], fuel: 0.64, g: [0.3, 0.2], boost: 0, power: 210, lap: { time: '0:48.2' } },
  '03_build_up': { rpm: 7900, gear: '5', speed: 146, tyre: [91, 93, 97, 99], fuel: 0.63, g: [0.1, 0.5], boost: 0, power: 360, lap: { time: '1:02.7' } },
  '04_shift': { rpm: 8450, gear: '5', speed: 151, shift: true, tyre: [92, 94, 98, 101], fuel: 0.63, g: [0.05, 0.45], boost: 0, power: 386, lap: { time: '1:03.9' } },
  '05_limiter': { rpm: 8700, gear: '5', speed: 152, limiter: true, tyre: [92, 94, 99, 102], fuel: 0.63, g: [0, 0.3], boost: 0, power: 380, lap: { time: '1:04.4' } },
  '05b_limiter_off': { rpm: 8700, gear: '5', speed: 152, limiter: true, off: true, tyre: [92, 94, 99, 102], fuel: 0.63, g: [0, 0.3], boost: 0, power: 380, lap: { time: '1:04.5' } },
  '06_drift_braking': { rpm: 7100, gear: '3', speed: 74, tyre: [98, 112, 104, 118], fuel: 0.12, g: [-0.9, -0.8], boost: 0, power: 120, lap: { time: '1:21.5' } },
};
const V = { rs26: tachRS, std26: tachStd, my27: tach27 };
fs.mkdirSync(OUT, { recursive: true });
for (const [v, tach] of Object.entries(V)) {
  for (const [k, s] of Object.entries(S)) {
    const body = screen() + speedDial(s, v) + gDial(s, v)
      + sideArc(s, v, 'L2', 'Fuel', `${Math.round(s.fuel * 100)}`, s.fuel, '%')
      + sideArc(s, v, 'R2', 'Power', `${s.power}`, s.power / 386, 'kW')
      + tach(s);
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><rect width="3840" height="2160" fill="#000"/>${DEFS}${body}</svg>`;
    fs.writeFileSync(`${OUT}/${v}_${k}.svg`, svg);
  }
}
console.log('ok');
