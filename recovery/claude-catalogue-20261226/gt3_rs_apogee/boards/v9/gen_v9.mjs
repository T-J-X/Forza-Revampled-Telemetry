// Gt3RsApogee board v9.2 generator: the 992.2 fully digital cluster (TJX 2026-12-15: "i want all").
// Three versions of one dash: rs26 (2026 GT3 RS, yellow ring), std26 (992.2 GT3 per ref 07), my27 (2027 layout, concept
// from TJX's chat photo). Scratch tool on D: (not repo code). node gen_v9.mjs OUTDIR ; then visual-review render-svg.
import fs from 'node:fs';
const OUT = process.argv[2];
const CX = 1920, CY = 1800;
// The game's GT3 RS (ordinal 3781): limit 9,000 (RESEARCH K4), shift 0.97 = 8,730 (REV-LIMITER-SPEC 5.2), scale top 10,000.
const LIM = 9000, SHIFT = 8730, TOP = 10000;
const ST1 = 0.75 * SHIFT, ST2 = 0.85 * SHIFT, ST3 = 0.93 * SHIFT;
const SWEEP0 = 1250;                                   // the lit sweep starts above idle (and past the "1"): nothing below idle stays lit
const A0 = -120, A1 = 120;                             // 240° sweep, 24° per 1,000 rpm (RESEARCH K3)
const ang = rpm => A0 + (A1 - A0) * Math.min(Math.max(rpm, 0), TOP) / TOP;
const f = n => n.toFixed(1);
const P = (cx, cy, r, d) => { const a = d * Math.PI / 180; return [cx + r * Math.sin(a), cy - r * Math.cos(a)]; };
const arc = (cx, cy, r, d0, d1) => { const [x0, y0] = P(cx, cy, r, d0), [x1, y1] = P(cx, cy, r, d1); return `M${f(x0)} ${f(y0)}A${r} ${r} 0 ${(d1 - d0) > 180 ? 1 : 0} 1 ${f(x1)} ${f(y1)}`; };
const seg = (cx, cy, r0, r1, d) => { const [a, b] = P(cx, cy, r0, d), [c, e] = P(cx, cy, r1, d); return `M${f(a)} ${f(b)}L${f(c)} ${f(e)}`; };
const TW = 'Titillium Web';
const T = (txt, size, col, x, y, o = {}) =>
  `<text x="${f(x)}" y="${f(y)}" font-family="${o.fam || TW}" font-weight="${o.w || 600}" font-size="${size}" fill="${col}" text-anchor="${o.anchor || 'middle'}" dominant-baseline="central"${o.italic ? ' font-style="italic"' : ''}${o.stroke ? ` stroke="${o.stroke}" stroke-width="${o.sw || 2}"` : ''}${o.ls ? ` letter-spacing="${o.ls}"` : ''}>${txt}</text>`;
const C = {
  ink: '#F4F3F1', live: '#E6E7EA', print: '#777A7F', dim: '#4E5156', rim: '#3A3C41', rimW: '#4E5156', segOff: '#25272B',
  yel: '#F2D31B', mustard: '#8C7A17', amber: '#FF9A2E', orange: '#FF5A2A', red: '#E0233A', redPrint: '#7A1622', hot: '#FFF6E0', redOff: '#2A0810',
  green: '#3FD58A', blue: '#4F8CFF',
};
const DEFS = `<defs><radialGradient id="hub" cx="0.4" cy="0.35" r="0.7"><stop offset="0" stop-color="#6E7176"/><stop offset="0.5" stop-color="#4A4D52"/><stop offset="1" stop-color="#1E2023"/></radialGradient></defs>`;
const D = { L2: [CX - 935, CY + 30, 165], L1: [CX - 525, CY + 10, 205], R1: [CX + 525, CY + 10, 205], R2: [CX + 935, CY + 30, 165] };
const TR = 252;

// --- the rev limiter, built into the tach: the 992.2's segmented shift-assist arc outside the scale (ref 07) ---
// 14 segments from stage 1 (0.75 × shift) to the shift point fill with the revs: yellow to stage 2, amber to stage 3,
// orange to shift. The last segment is the shift→limit sector: dim red from stage 3, steady red at shift, white-hot (on)
// and red-dark (off) on the limiter. The needle sweep keeps one colour; only this arc builds up.
const sectorCol = s => s.limiter ? (s.off ? C.redOff : C.hot) : s.rpm >= SHIFT ? C.red : s.rpm >= ST3 ? C.redPrint : C.segOff;
function shiftArc(s, r0, r1) {
  const n = 14, w = r1 - r0, rm = (r0 + r1) / 2;
  let o = '';
  for (let i = 0; i < n; i++) {
    const a = ST1 + (SHIFT - ST1) * i / n, b = ST1 + (SHIFT - ST1) * (i + 1) / n;
    const lit = s.rpm >= a + (b - a) * 0.5;
    const col = !lit ? C.segOff : a < ST2 ? C.yel : a < ST3 ? C.amber : C.orange;
    o += `<path d="${arc(CX, CY, rm, ang(a) + 0.5, ang(b) - 0.5)}" fill="none" stroke="${col}" stroke-width="${w}"/>`;
  }
  o += `<path d="${arc(CX, CY, rm, ang(SHIFT) + 0.5, ang(LIM))}" fill="none" stroke="${sectorCol(s)}" stroke-width="${w}"/>`;
  return o;
}
function needle(cx, cy, r0, r1, d, w, col = C.ink) {
  const [tx, ty] = P(cx, cy, r1, d), [bx, by] = P(cx, cy, r0, d), n = (d + 90) * Math.PI / 180;
  const ox = Math.sin(n) * w / 2, oy = -Math.cos(n) * w / 2;
  return `<path d="M${f(bx + ox)} ${f(by + oy)}L${f(tx + ox * 0.3)} ${f(ty + oy * 0.3)}L${f(tx - ox * 0.3)} ${f(ty - oy * 0.3)}L${f(bx - ox)} ${f(by - oy)}Z" fill="${col}"/>`;
}
// the model script: GT3 solid, RS outlined (as on the car); Titillium italic stands in for Porsche's lettering
const script = (x, y, size) => T('GT3', size, C.print, x - size * 0.62, y, { italic: true, w: 700 }) + T('RS', size, 'none', x + size * 1.02, y, { italic: true, w: 700, stroke: C.print, sw: 2 });
const shiftCue = s => s.rpm >= SHIFT;
function gearSpeedLow(s, v, y) {                       // rs26 and my27: gear left, speed right, under the hub
  const big = v === 'rs26';
  const gx = big ? CX - 78 : CX - 76, sx = big ? CX + 70 : CX + 40;
  const bar = shiftCue(s) ? `<rect x="${gx - 36}" y="${y + (big ? 62 : 52)}" width="72" height="9" rx="3" fill="${big ? C.yel : C.ink}"/>` : '';
  return T(s.gear, big ? 118 : 96, C.ink, gx, y, { w: 700 }) + bar + T(s.speed, big ? 82 : 64, C.ink, sx, y - 6, { w: 600 }) + T('km/h', big ? 28 : 26, C.print, sx, y + (big ? 46 : 38));
}

// rs26: the 2026 GT3 RS tach: a closed yellow ring with black numerals (mustard at rest, lit RS yellow with the revs).
function tachRS(s) {
  const R = 228, W = 64;
  let o = `<circle cx="${CX}" cy="${CY}" r="${TR + 13}" fill="none" stroke="${C.rim}" stroke-width="3"/>`;
  o += `<circle cx="${CX}" cy="${CY}" r="${R}" fill="none" stroke="${C.mustard}" stroke-width="${W}"/>`;
  o += `<path d="${arc(CX, CY, R, ang(LIM), A1)}" fill="none" stroke="${C.redPrint}" stroke-width="${W}"/>`;
  if (s.rpm > SWEEP0) o += `<path d="${arc(CX, CY, R, ang(SWEEP0), ang(Math.min(s.rpm, LIM)))}" fill="none" stroke="${C.yel}" stroke-width="${W}"/>`;
  for (let k = 0; k <= 10; k++) {
    const [x, y] = P(CX, CY, R, ang(k * 1000));
    o += T(k, k === 10 ? 48 : 60, '#000000', x, y, { w: 900 });
    if (k < 10) { const [hx, hy] = P(CX, CY, R, ang(k * 1000 + 500)); o += `<circle cx="${f(hx)}" cy="${f(hy)}" r="4.5" fill="#0A0A0A"/>`; }
  }
  o += `<circle cx="${CX}" cy="${CY}" r="${R - W / 2 - 1}" fill="#020202"/>`;
  o += shiftArc(s, TR + 18, TR + 38);
  o += script(CX, CY - 108, 46);
  o += gearSpeedLow(s, 'rs26', CY + 105);
  o += needle(CX, CY, -34, R + 4, ang(s.rpm), 12) + `<circle cx="${CX}" cy="${CY}" r="21" fill="url(#hub)"/>`;
  return o;
}

// std26: the 992.2 GT3 tach (ref 07): rim and inner circle, ticks, red 9-10 wedge, yellow outer needle, speed in the
// middle, the gear in a yellow box right of the speed, the GT3 RS script above it, the shift-assist arc outside.
function tachStd(s) {
  let o = `<circle cx="${CX}" cy="${CY}" r="${TR}" fill="#000" stroke="${C.rimW}" stroke-width="4"/>`;
  o += `<circle cx="${CX}" cy="${CY}" r="150" fill="none" stroke="${C.rim}" stroke-width="3"/>`;
  o += `<path d="${arc(CX, CY, TR - 16, ang(LIM), A1)}" fill="none" stroke="${C.redPrint}" stroke-width="26"/>`;
  for (let r = 0; r <= TOP; r += 250) {
    const major = r % 1000 === 0, mid = r % 500 === 0, passed = r >= SWEEP0 && r <= s.rpm;
    o += `<path d="${seg(CX, CY, TR - (major ? 28 : mid ? 20 : 12), TR - 4, ang(r))}" stroke="${r >= LIM ? '#B02A3A' : passed ? C.live : C.print}" stroke-width="${major ? 5 : 3}"/>`;
  }
  for (let k = 0; k <= 10; k++) { const [x, y] = P(CX, CY, 196, ang(k * 1000)); o += T(k, 54, k >= 1 && s.rpm >= k * 1000 + 100 ? C.ink : C.print, x, y, { w: 800 }); }
  o += shiftArc(s, TR + 12, TR + 32);
  o += script(CX - 12, CY - 100, 32);
  o += T(s.speed, 92, C.ink, CX - 58, CY - 6, { w: 600 }) + T('km/h', 30, C.print, CX - 58, CY + 54);
  const cue = shiftCue(s);
  o += `<rect x="${CX + 52}" y="${CY - 70}" width="96" height="112" rx="10" fill="none" stroke="${cue ? C.yel : '#6E6220'}" stroke-width="4"/>`;
  o += T(s.gear, 96, C.yel, CX + 100, CY - 14, { w: 700 });
  if (cue) o += `<rect x="${CX + 62}" y="${CY + 54}" width="76" height="9" rx="3" fill="${C.yel}"/>`;
  o += needle(CX, CY, 152, TR - 2, ang(s.rpm), 12, C.yel);
  return o;
}

// my27: the 2027 layout (concept from TJX's chat photo): ticks outside the rim, numerals inside, model script, red
// block, long needle, gear and speed under the hub, the shift-assist arc outside the ticks.
function tach27(s) {
  let o = `<circle cx="${CX}" cy="${CY}" r="${TR - 22}" fill="#000" stroke="${C.rimW}" stroke-width="4"/>`;
  for (let r = 0; r <= TOP; r += 200) {
    const major = r % 1000 === 0, passed = r >= SWEEP0 && r <= s.rpm;
    o += `<path d="${seg(CX, CY, TR - 18, TR + (major ? 16 : 6), ang(r))}" stroke="${r >= LIM ? '#B02A3A' : passed ? C.live : C.dim}" stroke-width="${major ? 6 : 4}"/>`;
  }
  o += `<path d="${arc(CX, CY, TR - 34, ang(LIM), A1)}" fill="none" stroke="${C.redPrint}" stroke-width="20"/>`;
  for (let k = 0; k <= 10; k++) { const [x, y] = P(CX, CY, 182, ang(k * 1000)); o += T(k, 52, k >= 1 && s.rpm >= k * 1000 + 100 ? C.ink : C.print, x, y, { w: 800 }); }
  o += shiftArc(s, TR + 24, TR + 44);
  o += script(CX, CY - 92, 40) + T('1/min x 1000', 20, C.print, CX, CY - 56);
  o += gearSpeedLow(s, 'my27', CY + 92);
  o += needle(CX, CY, -30, TR - 30, ang(s.rpm), 11) + `<circle cx="${CX}" cy="${CY}" r="22" fill="url(#hub)"/>`;
  return o;
}

// --- side dials ---
function rim(v, cx, cy, r) {
  let o = `<circle cx="${cx}" cy="${cy}" r="${r}" fill="#000" stroke="${v === 'rs26' ? C.rim : C.rimW}" stroke-width="3"/>`;
  if (v === 'my27') for (let a = -130; a <= 130; a += 13) o += `<path d="${seg(cx, cy, r + 2, r + 10, a)}" stroke="${C.rim}" stroke-width="3"/>`;
  return o;
}
// the car page (the RS's aero page, made a tyre page: the game sends no aero setting): four tyre temperatures,
// throttle up the right of the ring, brake up the left. No second speed readout.
function carDial(s, v) {
  const [cx, cy, r] = D.L1;
  let o = rim(v, cx, cy, r);
  const tr = r - 18, live = v === 'rs26' ? C.yel : '#D8D9DC';
  o += `<path d="${arc(cx, cy, tr, 40, 140)}" fill="none" stroke="#1A1B1E" stroke-width="10"/><path d="${arc(cx, cy, tr, 220, 320)}" fill="none" stroke="#1A1B1E" stroke-width="10"/>`;
  if (s.thr > 0.01) o += `<path d="${arc(cx, cy, tr, 140 - 100 * s.thr, 140)}" fill="none" stroke="${live}" stroke-width="10"/>`;
  if (s.brk > 0.01) o += `<path d="${arc(cx, cy, tr, 220, 220 + 100 * s.brk)}" fill="none" stroke="${C.red}" stroke-width="10"/>`;
  const car = `M${cx - 22} ${cy - 58}Q${cx} ${cy - 70} ${cx + 22} ${cy - 58}L${cx + 28} ${cy + 40}Q${cx} ${cy + 56} ${cx - 28} ${cy + 40}Z`;
  o += `<path d="${car}" fill="none" stroke="${C.print}" stroke-width="3"/>`;
  const tc = t => t >= 110 ? C.red : t >= 100 ? C.amber : t >= 75 ? C.green : C.blue;
  [[-1, -1, 0], [1, -1, 1], [-1, 1, 2], [1, 1, 3]].forEach(([sx, sy, i]) => {
    const x = cx + sx * 38, y = cy + sy * 36 - 8;
    o += `<rect x="${x - 6}" y="${y - 15}" width="12" height="30" rx="3" fill="${tc(s.tyre[i])}"/>`;
    o += T(s.tyre[i], 32, C.ink, cx + sx * 96, y, { w: 700 });
  });
  o += T('Tyres °C', 38, C.print, cx, cy - 116, { w: 700 }) + T('BRK', 42, C.print, cx - 54, cy + 134, { w: 700 }) + T('THR', 42, C.print, cx + 54, cy + 134, { w: 700 });
  return o;
}
// G-force: one scale, rings at 0.5 g and 1.0 g labelled once; the dot is live, the total g and the lap time under it.
function gDial(s, v) {
  const [cx, cy, r] = D.R1;
  let o = rim(v, cx, cy, r);
  [60, 120].forEach(rr => { o += `<circle cx="${cx}" cy="${cy}" r="${rr}" fill="none" stroke="#2E3034" stroke-width="2"/>`; });
  o += `<path d="M${cx - 150} ${cy}H${cx + 150}M${cx} ${cy - 150}V${cy + 150}" stroke="#2E3034" stroke-width="2"/>`;
  const [gx, gy] = s.g || [0, 0];
  o += T('G-Force', 40, C.print, cx, cy - 158, { w: 700 });
  o += T('0.5', 22, C.print, cx + 48, cy - 50, { anchor: 'start' }) + T('1.0 g', 22, C.print, cx + 90, cy - 92, { anchor: 'start' });
  o += `<circle cx="${f(cx + gx * 120)}" cy="${f(cy - gy * 120)}" r="13" fill="${v === 'rs26' ? C.yel : C.ink}"/>`;
  o += T(Math.hypot(gx, gy).toFixed(1), 34, C.ink, cx - 84, cy + 158, { w: 700 }) + T('g', 26, C.print, cx - 44, cy + 160);
  o += T(s.lap ? s.lap.time : '0:00.0', 34, C.ink, cx + 66, cy + 158, { w: 700 });
  return o;
}
function sideArc(s, v, key, label, val, frac, unit, slow = false) {
  const [cx, cy, r] = D[key];
  let o = rim(v, cx, cy, r);
  o += `<path d="${arc(cx, cy, r - 16, -120, 120)}" fill="none" stroke="#1E2023" stroke-width="10"/>`;
  const col = slow ? (frac < 0.15 ? C.amber : v === 'rs26' ? '#6E6220' : C.print) : v === 'rs26' ? C.yel : '#D8D9DC';
  if (frac > 0.02) o += `<path d="${arc(cx, cy, r - 16, -120, -120 + 240 * Math.min(frac, 1))}" fill="none" stroke="${col}" stroke-width="10"/>`;
  o += T(val, 56, C.ink, cx, cy - 4, { w: 600 }) + (unit ? T(unit, 44, C.print, cx, cy + 50, { w: 700 }) : '') + T(label, 40, C.print, cx, cy - 66, { w: 700 });
  return o;
}

// power full scale: the car's rated 386 kW (RESEARCH K4); in code it comes from the car database, not a constant
const PMAX = 386;
const S = {
  '01_idle': { thr: 0, brk: 0, rpm: 900, gear: 'N', speed: 0, tyre: [41, 41, 39, 40], fuel: 0.82, g: [0, 0], power: 4 },
  '02_mid_cruise': { thr: 0.45, brk: 0, rpm: 5200, gear: '4', speed: 118, tyre: [82, 84, 88, 90], fuel: 0.64, g: [0.3, 0.2], power: 210, lap: { time: '0:48.2' } },
  '03a_stage1': { thr: 1, brk: 0, rpm: 6800, gear: '5', speed: 132, tyre: [88, 90, 94, 96], fuel: 0.63, g: [0.1, 0.5], power: 320, lap: { time: '0:59.8' } },
  '03b_stage2': { thr: 1, brk: 0, rpm: 7700, gear: '5', speed: 141, tyre: [90, 92, 96, 98], fuel: 0.63, g: [0.1, 0.5], power: 360, lap: { time: '1:01.4' } },
  '03_build_up': { thr: 1, brk: 0, rpm: 8350, gear: '5', speed: 148, tyre: [91, 93, 97, 99], fuel: 0.63, g: [0.1, 0.45], power: 380, lap: { time: '1:02.7' } },
  '04_shift': { thr: 1, brk: 0, rpm: 8760, gear: '5', speed: 152, tyre: [92, 94, 98, 101], fuel: 0.63, g: [0.05, 0.45], power: 386, lap: { time: '1:03.9' } },
  '05_limiter': { thr: 1, brk: 0, rpm: 9000, gear: '5', speed: 154, limiter: true, tyre: [92, 94, 99, 102], fuel: 0.63, g: [0, 0.3], power: 380, lap: { time: '1:04.4' } },
  '05b_limiter_off': { thr: 1, brk: 0, rpm: 9000, gear: '5', speed: 154, limiter: true, off: true, tyre: [92, 94, 99, 102], fuel: 0.63, g: [0, 0.3], power: 380, lap: { time: '1:04.5' } },
  '06_drift_braking': { thr: 0.2, brk: 0.75, rpm: 7100, gear: '3', speed: 74, tyre: [98, 112, 104, 118], fuel: 0.12, g: [-0.9, -0.8], power: 120, lap: { time: '1:21.5' } },
};
const V = { rs26: tachRS, std26: tachStd, my27: tach27 };
fs.mkdirSync(OUT, { recursive: true });
for (const [v, tach] of Object.entries(V)) {
  for (const [k, s] of Object.entries(S)) {
    const body = carDial(s, v) + gDial(s, v)
      + sideArc(s, v, 'L2', 'Fuel %', `${Math.round(s.fuel * 100)}`, s.fuel, '', true)
      + sideArc(s, v, 'R2', 'Power', `${s.power}`, s.power / PMAX, 'kW')
      + tach(s);
    fs.writeFileSync(`${OUT}/${v}_${k}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><rect width="3840" height="2160" fill="#000"/>${DEFS}${body}</svg>`);
  }
}
console.log('ok');
