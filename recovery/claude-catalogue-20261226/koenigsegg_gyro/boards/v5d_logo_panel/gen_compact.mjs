// KoenigseggGyro, the compact layout for tight binnacles: box 1200 x 540 round (0, 0), corners r 80 (scrim\compact\COMPACT-BOX.md), 2026-12-22.
// The Jesko display's own face at 1.37 x: gear in the tile at 12, revs both ways up to it, the band with the shift arrows, speed in the foot tile.
// Outside the lime circle everything turns with the wheel, inside it stays level, as on the car.
// Usage: node gen5c.mjs OUTDIR REPO [LEVEL]
import fs from 'node:fs';
const OUT = process.argv[2] || '.', REPO = process.argv[3], LEVEL = Number(process.argv[4] || 0.45);
const rad = d => d * Math.PI / 180, f = n => (Math.round(n * 100) / 100).toString();
const P = (r, deg) => [r * Math.sin(rad(deg)), -r * Math.cos(rad(deg))];           // 0 at 12, clockwise
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
const toLin = c => { c /= 255; return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; };
const toS = l => Math.round(255 * (l <= 0.0031308 ? l * 12.92 : 1.055 * l ** (1 / 2.4) - 0.055));
const ch = h => [1, 3, 5].map(i => toLin(parseInt(h.slice(i, i + 2), 16)));
const hex = l => '#' + l.map(v => toS(clamp(v, 0, 1)).toString(16).padStart(2, '0')).join('').toUpperCase();
const lum = h => { const [r, g, b] = ch(h); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
const dim = (h, k) => hex(ch(h).map(v => v * k));                                    // linear light
const mix = (a, b, t) => { const x = ch(a), y = ch(b); return hex(x.map((v, i) => v * (1 - t) + y[i] * t)); };
const toLum = (h, y) => dim(h, y / lum(h));
// ---- geometry, local px of the compact box
export const G = {
  box: [1200, 540, 80], ring: [231, 258], cells: 6, step: 9.5, hi: 33, fan: [98.5, 136.5], lime: 289, limeClip: 242, limeGap: 4.7,
  gear: { cap: 168, y: -159, top: 129, bottom: 96, tileY: -62 }, band: { h: 32.5, tip: 259, nose: 82 },
  arrow: { tip: 246, head: 44, half: 22, tail: 27, t0: 14.5, t1: 12, end: 4, ch: 7 }, rpm: { cap: 50, adv: 45 },
  pointer: { nose: 269, len: 63, half: 23.6 }, panel: { y0: 39.5, y1: 88, r: 214 }, logo: { w: 268, y: 63.7 },
  speed: { cap: 88, y: 146, adv: 81, top: 94, half: 139, foot: 141 }, unit: { cap: 42, y: 223 },
  chevron: { x: 158, y: -96, w: 25, h: 24, pitch: 23, t: 8 }, corner: [321, 352], icon: { at: [377, -173], r: 43 }, name: { cap: 42, x: 410, y: 150 },
};
const C = { ground: '#000000', cell: '#5B45B8', band: '#5140AC', panel: '#231C52', tile: '#4F3EA6', lime: '#B8E840', ink: '#F2EEF8', edge: '#000000' };
C.band = dim(C.band, 0.72); C.tile = dim(C.tile, 0.54); C.limeS = toLum(C.lime, LEVEL); C.inkS = toLum(C.ink, LEVEL); C.logo = LEVEL < 0.3 ? C.inkS : '#A9ABB2';
C.own = toLum(C.ink, Math.min(LEVEL, 0.195)); C.cellS = dim(C.cell, 0.8);   // own = lettering the car does not have: it keeps the general cap
 C.limeOff = dim(C.lime, 0.045); C.strobeOff = dim(C.lime, 0.2);
const T = (s, x, y, cap, o = {}) => `<text x="${f(x)}" y="${f(y + cap / 2)}" font-family="${o.font || 'Russo One'}" font-weight="${o.w || 400}" font-size="${f(cap / (o.cr || 0.7))}" fill="${o.c || C.ink}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${f(o.ls || 0)}">${s}</text>`;
const D = (s, x, y, cap, adv, o = {}) => [...s].map((c, i) => T(c, x + (i - (s.length - 1) / 2) * adv, y, cap, o)).join('');   // fixed advance
function cell(r0, r1, a0, a1, fill) {
  const p = [P(r1, a0), P(r1, a1), P(r0, a1), P(r0, a0)].map(q => q.map(f).join(' '));
  return `<path d="M${p[0]} A${f(r1)} ${f(r1)} 0 0 1 ${p[1]} L${p[2]} A${f(r0)} ${f(r0)} 0 0 0 ${p[3]} Z" fill="${fill}"/>`;
}
const logoSvg = REPO ? fs.readFileSync(`${REPO}/assets/logos/svg/porsche.svg`, 'utf8').replace(/\s+/g, ' ') : '';
const logoPath = (logoSvg.match(/<path d="([^"]+)"/) || [, ''])[1];                  // in a 240 x 16 box
// v5d: the driven car's mark on the panel. LOGO=koenigsegg: the lettering alone, with the line under it that breaks at each g and
// the high i, as photos 01 to 03 show the Jesko's screen (198 px wide there). Any other: its badge, as tall as the panel allows.
const LOGO = process.env.LOGO || 'porsche', markSvg = n => fs.readFileSync(`${REPO}/assets/logos/svg/${n}.svg`, 'utf8').replace(/\s+/g, ' ');
function mark(w, y, tall) {
  if (LOGO === 'porsche') { const k = w / 240; return `<g transform="translate(${-w / 2} ${f(y - 8 * k)}) scale(${f(k * 100) / 100})"><path d="${logoPath}" fill="${C.logo}"/></g>`; }
  if (LOGO === 'koenigsegg') {
    const svg = markSvg(LOGO), d = svg.match(/<path d="([^"]+)"/)[1], vw = +svg.match(/viewBox="([^"]+)"/)[1].split(' ')[2], W = w * 198 / 206, k = W / 3216.6;   // k: board px per px of the 4096 px art
    const X = v => f((v - 905 - 3191 / 2) * k), Y = v => f(y + (v - 556.5) * k), q = (x0, x1, y0, y1, s = 0.11) => `<path d="M${X(x0 + s * (y1 - y0))} ${Y(y0)} L${X(x1 + s * (y1 - y0))} ${Y(y0)} L${X(x1)} ${Y(y1)} L${X(x0)} ${Y(y1)} Z" fill="${C.logo}"/>`;
    return `<clipPath id="lt"><rect x="${f(-W / 2 - 3)}" y="${f(y - 40)}" width="${f(W + 6)}" height="80"/></clipPath><g clip-path="url(#lt)"><g transform="translate(${f(-(905 + 3191 / 2) * k)} ${f(y - 556.5 * k)}) scale(${k * 4096 / vw})"><path d="${d}" fill="${C.logo}" stroke="${C.logo}" stroke-width="${25.6 * vw / 4096}"/></g></g>` + q(886, 2373, 707, 783) + q(2740, 3390, 707, 783) + q(2292, 2422, 330, 372);
  }
  const svg = markSvg(LOGO), d = svg.match(/<path d="([^"]+)"/)[1], [, , vw, vh] = svg.match(/viewBox="([^"]+)"/)[1].split(' ').map(Number), k = tall / vh;
  return `<g transform="translate(${f(-vw * k / 2)} ${f(y - tall / 2)}) scale(${k})"><path d="${d}" fill="${C.logo}"/></g>`;
}
const grad = (id, x1, y1, x2, y2, stops) => `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${f(x1)}" y1="${f(y1)}" x2="${f(x2)}" y2="${f(y2)}">${stops.map(([o, c, a]) => `<stop offset="${o}" stop-color="${c}"${a === undefined ? '' : ` stop-opacity="${a}"`}/>`).join('')}</linearGradient>`;

function defs() {
  const [w, h, r] = G.box;
  return `<defs><clipPath id="box"><rect x="${-w / 2}" y="${-h / 2}" width="${w}" height="${h}" rx="${r}"/></clipPath>`
    + `<clipPath id="lim"><rect x="${-w / 2}" y="${-G.limeClip}" width="${w}" height="${2 * G.limeClip}"/></clipPath>`
    + `<clipPath id="disc"><circle r="${G.panel.r}"/></clipPath>`
    + grad('bandg', 0, -G.band.h, 0, G.band.h, [[0, dim(C.band, 1.22)], [0.5, C.band], [1, dim(C.band, 0.8)]]) + '</defs>';
}
// the two pictograms of the full layout, larger and without their unit
const S = C.inkS;
const icon = {
  thr: `<g transform="scale(1.62) translate(0 0.5)"><path d="M-7.5 -15 L5.5 -15 L10 9.5 L-3.5 9.5 Z" fill="${S}"/><path d="M-12 14 H12" stroke="${S}" stroke-width="3.4" stroke-linecap="round"/><g stroke="${C.edge}" stroke-width="2"><path d="M-5.8 -9.4 H6.6"/><path d="M-4.8 -4 H7.6"/><path d="M-3.9 1.4 H8.6"/></g></g>`,
  brk: `<g transform="scale(1.62) translate(-1.6 1.6)"><circle r="12.2" fill="none" stroke="${S}" stroke-width="3.6"/><circle r="4.4" fill="${S}"/><path d="M5.6 -17 A18 18 0 0 1 17 -5.6 L12 -3.9 A12.6 12.6 0 0 0 3.9 -12 Z" fill="${S}"/></g>`,
};
function outer(st) {                                                                  // turns with the wheel
  const [w] = G.box, p = G.pointer, h = p.half / 17.9; let s = '';
  for (const sx of [-1, 1]) {
    const x0 = p.nose + p.len - 4, W = w / 2 + 30 - x0;
    s += `<rect x="${f(sx < 0 ? -x0 - W : x0)}" y="-9" width="${f(W)}" height="18" fill="${C.cellS}"/>`;
    for (const y of [-15.5, 15.5]) s += `<rect x="${f(sx < 0 ? -x0 - W : x0)}" y="${f(y - 2.3)}" width="${f(W)}" height="4.6" fill="${C.limeS}"/>`;
    const X = d => f(p.nose + (47.3 - d) * p.len / 47.3), Y = y => f(y * h);
    const half = k => `C${X(0.2)} ${Y(-3.4 * k)} ${X(1.8)} ${Y(-6.4 * k)} ${X(4)} ${Y(-9.6 * k)} L${X(8.6)} ${Y(-15.4 * k)} C${X(10.2)} ${Y(-17.3 * k)} ${X(11.8)} ${Y(-18 * k)} ${X(14.5)} ${Y(-17.9 * k)} C${X(24)} ${Y(-17.6 * k)} ${X(38)} ${Y(-11 * k)} ${X(47.3)} 0`;
    s += `<g transform="scale(${sx} 1)"><path d="M${X(0)} 0 ${half(1)} Z M${X(0)} 0 ${half(-1)} Z" fill="${C.cell}"/><path d="M${X(1)} 0 H${X(46)}" stroke="${C.cell}" stroke-width="1.6"/></g>`;
  }
  const arc = (a0, a1) => `<path d="M${P(G.lime, a0).map(f).join(' ')} A${G.lime} ${G.lime} 0 0 1 ${P(G.lime, a1).map(f).join(' ')}" stroke="${C.limeS}" stroke-width="4.8" fill="none"/>`, g = G.limeGap;
  s += `<g clip-path="url(#lim)">${arc(90 + g, 160)}${arc(20, 90 - g)}${arc(200, 270 - g)}${arc(270 + g, 340)}</g>`;
  for (const [sx, v, ic] of [[-1, st.thr, 'thr'], [1, st.brk, 'brk']]) {
    for (let i = 0; i < 6; i++) { const a = sx * (90 - (9 + 6.18 * i)); s += cell(...G.corner, a - 2.55, a + 2.55, mix(C.cell, C.ink, clamp(1 - Math.abs(v * 5 - i), 0, 1))); }
    s += `<g transform="translate(${sx * G.icon.at[0]} ${G.icon.at[1]})"><circle r="${G.icon.r}" fill="${C.edge}" stroke="${C.limeS}" stroke-width="4.2"/>${icon[ic]}</g>`;
  }
  return s + T('POWER', -G.name.x, G.name.y, G.name.cap, { c: C.own }) + T('BOOST', G.name.x, G.name.y, G.name.cap, { c: C.own });
}
const nose = (g) => {
  const b = G.band, k = b.h / 23.7, h = b.h + g, x0 = b.tip - b.nose, t = b.tip + 1.5 * g;
  return `M${f(-x0)} ${f(-h)} H${f(x0)} C${f(x0 + 30 * k)} ${f(-h)} ${f(t - 12 * k)} ${f(-10.2 * k - 0.6 * g)} ${f(t)} 0 C${f(t - 12 * k)} ${f(10.2 * k + 0.6 * g)} ${f(x0 + 30 * k)} ${f(h)} ${f(x0)} ${f(h)} H${f(-x0)} C${f(-x0 - 30 * k)} ${f(h)} ${f(-t + 12 * k)} ${f(10.2 * k + 0.6 * g)} ${f(-t)} 0 C${f(-t + 12 * k)} ${f(-10.2 * k - 0.6 * g)} ${f(-x0 - 30 * k)} ${f(-h)} ${f(-x0)} ${f(-h)} Z`;
};
const calm = (c, st) => st.limiter && lum(c) > 0.5 ? toLum(c, 0.5) : c;               // on the limiter (and 0.5 s after it) no lit ring cell is above 0.50, so the shift stays the brightest moment
function core(st) {                                                                   // stays level
  let s = ''; const shift = st.rpm >= st.shift, frac = clamp(st.rpm / st.max, 0, 1), zone = st.shift / st.max, R1 = G.ring[1], gp = 0.55;
  const lo = 90, hi = G.hi, head = st.limiter ? hi : lo - frac * (lo - hi), red = lo - zone * (lo - hi);
  for (let i = 0; i < G.cells; i++) {
    const from = lo - G.step * i - gp, to = lo - G.step * (i + 1) + gp;
    for (const sx of [-1, 1]) {
      const c = (x0, x1, col) => { if (x0 - x1 > 0.05) s += sx > 0 ? cell(...G.ring, x1, x0, col) : cell(...G.ring, -x0, -x1, col); };
      c(from, to, C.cell); if (head < from) c(from, Math.max(to, head), calm(to < red ? C.lime : C.ink, st));
    }
  }
  for (const [sx, v] of [[-1, st.power], [1, st.boost]]) {
    const [a, foot] = G.fan, headA = foot - v * (foot - a);
    for (let x = a - G.step; x < foot - 0.5; x += G.step) {
      const x0 = x + gp, x1 = Math.min(x + G.step, foot) - gp, c = (p, q, col) => { if (q - p > 0.05) s += sx > 0 ? cell(...G.ring, p, q, col) : cell(...G.ring, -q, -p, col); };
      c(x0, x1, C.cellS); if (headA < x1) c(Math.max(x0, headA), x1, calm(C.ink, st));
    }
  }
  const t = G.gear, ta = 29.4, e = P(R1, ta);
  s += `<path d="M${f(-e[0])} ${f(e[1])} A${R1} ${R1} 0 0 1 ${f(e[0])} ${f(e[1])} L${t.bottom} ${t.tileY} H${-t.bottom} Z" fill="${C.tile}"/>` + gear(st.gear);
  const e0 = P(R1, G.speed.foot);
  s += `<path d="M${-G.speed.half} ${G.speed.top} H${G.speed.half} L${e0.map(f).join(' ')} A${R1} ${R1} 0 0 1 ${f(-e0[0])} ${f(e0[1])} Z" fill="${C.tile}"/>`;
  s += `<g clip-path="url(#disc)"><rect x="-230" y="${G.panel.y0}" width="460" height="${G.panel.y1 - G.panel.y0}" fill="${C.panel}"/></g>`;
  s += mark(G.logo.w, G.logo.y, 34);
  s += D(String(st.mph).padStart(3, '0'), 0, G.speed.y, G.speed.cap, G.speed.adv) + T('MPH', 0, G.unit.y, G.unit.cap, { c: C.limeS });
  // the shift cue stands on both sides of the gear: there is no room under it, as there is in the full layout
  if (shift) for (const sx of [-1, 1]) { const q = G.chevron, a = o => `M${-q.w} ${o + q.h / 2} L0 ${o - q.h / 2} L${q.w} ${o + q.h / 2}`; s += `<path transform="translate(${sx * q.x} ${q.y})" d="${a(-q.pitch / 2)} ${a(q.pitch / 2)}" fill="none" stroke="${C.lime}" stroke-width="${q.t}" stroke-linejoin="round" stroke-linecap="round"/>`; }
  s += `<path d="${nose(4)}" fill="${C.ground}"/><path d="${nose(0)}" fill="url(#bandg)"/>`;
  if (st.limiter) { const l = dim(C.lime, st.rim), x = G.band.tip + 1; s += grad('rim', -x, 0, x, 0, [[0, l, 1], [0.16, l, 1], [0.29, l, 0], [0.71, l, 0], [0.84, l, 1], [1, l, 1]]) + `<path d="${nose(2)}" fill="none" stroke="url(#rim)" stroke-width="4"/>`; }
  s += D(String(Math.round(st.rpm)).padStart(4, '0'), 0, 0, G.rpm.cap, G.rpm.adv);
  const q = G.arrow, k = q.head / 35.1, v = q.half / 17.6, xb = q.tip - q.head, xe = xb - q.tail, fill = st.limiter ? 1 : clamp((st.rpm / st.shift - 0.92) / 0.08, 0, 1);
  const headP = `M${q.tip} 0 C${f(q.tip - 7 * k)} ${f(-7.4 * v)} ${f(xb + 14 * k)} ${f(-15.6 * v)} ${f(xb)} ${-q.half} V${q.half} C${f(xb + 14 * k)} ${f(15.6 * v)} ${f(q.tip - 7 * k)} ${f(7.4 * v)} ${q.tip} 0 Z`;
  const tailP = `M${f(xb + 0.4)} ${-q.t0} L${f(xe + q.ch)} ${-q.t1} L${f(xe)} ${-q.end} V${q.end} L${f(xe + q.ch)} ${q.t1} L${f(xb + 0.4)} ${q.t0} Z`;
  for (const sx of [-1, 1]) {
    s += `<g transform="scale(${sx} 1)"><path d="${tailP} ${headP}" fill="${C.limeOff}"/>`;
    if (fill > 0) { const x1 = xe + (q.tip - xe) * fill, id = `ar${sx < 0 ? 'l' : 'r'}`; s += `<clipPath id="${id}"><rect x="${f(xe - 1)}" y="-30" width="${f(x1 - xe + 1)}" height="60"/></clipPath><g clip-path="url(#${id})"><path d="${tailP}" fill="${C.lime}"/><path d="${headP}" fill="${st.limiter && !st.on ? C.strobeOff : C.lime}"/></g>`; }
    s += '</g>';
  }
  return s;
}
const gear = (g) => g.length < 2 ? T(g, 0, G.gear.y, G.gear.cap) : `<g transform="translate(-2 0) scale(0.74 1)">${T(g, 0, G.gear.y, G.gear.cap)}</g>`;
const base = { max: 8500, shift: 8200, thr: 0, brk: 0, glon: 0, limiter: false };
const states = [
  { ...base, id: '01_idle', gear: 'N', rpm: 900, mph: 0, tripA: 0, tripB: 0, power: 0, boost: 0, steer: 0, glat: 0 },
  { ...base, id: '02_mid_cruise', thr: 0.45, glon: 0.2, gear: '4', rpm: 4300, mph: 80, tripA: 12, tripB: 3, power: 0.3, boost: 0.35, steer: -6, glat: -0.15 },
  { ...base, id: '03_build_up', thr: 1, glon: 0.6, gear: '4', rpm: 7900, mph: 122, tripA: 12, tripB: 3, power: 0.85, boost: 0.8, steer: 2, glat: 0.1 },
  { ...base, id: '04_shift', thr: 1, glon: 0.5, gear: '4', rpm: 8250, mph: 127, tripA: 12, tripB: 3, power: 0.92, boost: 0.88, steer: 2, glat: 0.1 },
  { ...base, id: '05_limiter', thr: 1, glon: 0.3, gear: '5', rpm: 8500, mph: 156, tripA: 87, tripB: 41, power: 0.95, boost: 0.9, steer: 2, glat: 0.2, limiter: true, on: true, rim: 0.6 },
  { ...base, id: '05b_limiter_off', thr: 1, glon: 0.3, gear: '5', rpm: 8500, mph: 156, tripA: 87, tripB: 41, power: 0.95, boost: 0.9, steer: 2, glat: 0.2, limiter: true, on: false, rim: 0.6 },
  { ...base, id: '06_drift_braking', thr: 0, brk: 0.85, glon: -1.1, gear: '3', rpm: 5800, mph: 58, tripA: 23, tripB: 6, power: 0.2, boost: 0.25, steer: 55, glat: 1.0 },
  { ...base, id: '07_tenth_gear', max: 7200, shift: 6900, thr: 0.6, glon: 0.1, gear: '10', rpm: 10400, mph: 204, tripA: 0, tripB: 0, power: 0.6, boost: 0.5, steer: -40, glat: -0.4 },
];

for (const st of states) {
  if (!['02_mid_cruise'].includes(st.id)) continue; st.id += '_' + LOGO;
  if (st.id === '07_tenth_gear') { st.max = 12000; st.shift = 11500; }
  const tilt = clamp(st.steer * 0.1, -4, 4), [w, h, r] = G.box;
  const inner = `<g transform="translate(1920 1080)">${defs()}<g clip-path="url(#box)"><rect x="${-w / 2}" y="${-h / 2}" width="${w}" height="${h}" rx="${r}" fill="${C.ground}"/><g transform="rotate(${f(tilt)})">${outer(st)}</g>${core(st)}</g></g>`;
  fs.writeFileSync(`${OUT}/c_${st.id}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><rect width="3840" height="2160" fill="#000000"/>${inner}</svg>`);
}
fs.writeFileSync(`${OUT}/geom_compact.json`, JSON.stringify(G, null, 1)); console.log(states.map(s => s.id).join(' '));
