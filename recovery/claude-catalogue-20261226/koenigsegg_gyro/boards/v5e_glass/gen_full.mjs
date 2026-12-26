// KoenigseggGyro board v5: the Jesko SmartCluster measured off the rectified photos ref_02 and ref_03 (measure\), 2026-12-22.
// All px are local 4K px round the pivot, y down, screen width W = 640 (measured shares x 640/660).
// Usage: node gen5.mjs OUTDIR REPO       then: visual-review render-svg OUTDIR/<state>.svg --out <state>.png
import fs from 'node:fs';
const OUT = process.argv[2] || '.', REPO = process.argv[3], LEVEL = Number(process.argv[4] || 0.45);   // LEVEL = one constant light for the print that never changes: Real 0.45, Dim 0.195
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
// ---- geometry
export const G = {
  C: [1920, 1790], W: 640, H: 384,
  ring: [169.2, 188.3], fine: [156, 166.8], label: 147, lime: 210.9, limeClip: 176.6, limeGap: 4.7,
  panelR: 137.3, band: { h: 23.7, tip: 189, nose: 61 }, arrow: { tip: 179.5, head: 35.1, half: 17.6, tail: 19.8, t0: 11.5, t1: 9.5, end: 3, ch: 5.3 },
  pointer: { nose: 196.2, len: 46, half: 17.2 },
  tile: { top: 40, bottom: 28.6, y: -128.5 }, corner: [233.8, 257.2],
  frame: { hw: 379, top: -266, R: 1800, r: 34, yb: 340, rb: 1 }, hub: { y: 221, r: 448 },
  gm: { c: [-500, 0], r: 100 }, floor: 285,
};
const ENV = { x0: 1200, y0: 1515, x1: 2640, y1: 2075 };
const C = { ground: '#08071A', cell: '#5B45B8', band: '#5140AC', panel: '#231C52', tile: '#4F3EA6', lime: '#B8E840', ink: '#F2EEF8', edge: '#05040F' };
// print that never changes has one constant light (LEVEL); live parts are full light
C.logo = LEVEL < 0.3 ? C.inkS || toLum(C.ink, LEVEL) : '#A9ABB2'; C.band = dim(C.band, 0.72); C.tile = dim(C.tile, 0.72); C.limeN = toLum(C.lime, LEVEL); C.inkN = toLum(C.ink, LEVEL); C.limeS = toLum(C.lime, LEVEL); C.inkS = toLum(C.ink, LEVEL); C.cellS = dim(C.cell, 0.8); C.limeOff = dim(C.lime, 0.045); C.strobeOff = dim(C.lime, 0.2);
const T = (s, x, y, cap, o = {}) => `<text x="${f(x)}" y="${f(y + cap / 2)}" font-family="${o.font || 'Russo One'}" font-weight="${o.w || 400}" font-size="${f(cap / (o.cr || 0.7))}" fill="${o.c || C.ink}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${f(o.ls || 0)}">${s}</text>`;
const D = (s, x, y, cap, adv, o = {}) => [...s].map((c, i) => T(c, x + (i - (s.length - 1) / 2) * adv, y, cap, o)).join('');   // fixed advance
// letters standing on the ring, each at the angle measured on the car
const arcText = (s, r, at, cap, o = {}) => [...s].map((c, i) => { const [x, y] = P(r, at[i]); return `<g transform="translate(${f(x)} ${f(y)}) rotate(${f(at[i] + 180)})">${T(c, 0, 0, cap, o)}</g>`; }).join('');
function cell(r0, r1, a0, a1, fill) {
  const p = [P(r1, a0), P(r1, a1), P(r0, a1), P(r0, a0)].map(q => q.map(f).join(' '));
  return `<path d="M${p[0]} A${f(r1)} ${f(r1)} 0 0 1 ${p[1]} L${p[2]} A${f(r0)} ${f(r0)} 0 0 0 ${p[3]} Z" fill="${fill}"/>`;
}
const outline = (d) => {                                                             // the frame's outline moved in by d px
  const { hw, top, R, r, yb, rb } = G.frame, RR = R - d, H = hw - d, rr = Math.max(2, r - d), rd = Math.max(2, rb - d), cy = top + R;
  const xe = (H - rr) / (1 - rr / RR), ye = cy - Math.sqrt(RR * RR - xe * xe), sy = ye + rr * Math.sqrt(RR * RR - xe * xe) / RR, b = yb - d;
  return `M${f(-xe)} ${f(ye)} A${f(RR)} ${f(RR)} 0 0 1 ${f(xe)} ${f(ye)} A${f(rr)} ${f(rr)} 0 0 1 ${f(H)} ${f(sy)} L${f(H)} ${f(b - rd)} A${f(rd)} ${f(rd)} 0 0 1 ${f(H - rd)} ${f(b)} L${f(-H + rd)} ${f(b)} A${f(rd)} ${f(rd)} 0 0 1 ${f(-H)} ${f(b - rd)} L${f(-H)} ${f(sy)} A${f(rr)} ${f(rr)} 0 0 1 ${f(-xe)} ${f(ye)} Z`;
};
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
// v5e: the picture lies behind glass (Project Lead 2026-12-22 20:10, after TJX's film): glass.py lays the light and the frame's shadow over it.
// The metal is the passed plates, developed darker (orch-hypercar 20:11, Lead - Design 20:13): the drawing's greys follow at half their light.
const metal = s => s.replace(/#([0-9A-Fa-f]{6})/g, h => { const [r, g, b] = [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16)); return Math.max(r, g, b) - Math.min(r, g, b) <= 14 && r > 2 ? dim(h, 0.5) : h; });
const grad = (id, x1, y1, x2, y2, stops) => `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${f(x1)}" y1="${f(y1)}" x2="${f(x2)}" y2="${f(y2)}">${stops.map(([o, c, a]) => `<stop offset="${o}" stop-color="${c}"${a === undefined ? '' : ` stop-opacity="${a}"`}/>`).join('')}</linearGradient>`;

function defs(st) {
  const L = -135 + 25 * st.glat, v = [Math.cos(rad(L)), Math.sin(rad(L))];
  const lit = (id, R, stops) => grad(id, v[0] * R, v[1] * R, -v[0] * R, -v[1] * R, stops);
  return '<defs>'
    + lit('edge', 430, [[0, '#9A9EA5'], [0.16, '#8C9097'], [0.36, '#2B2D31'], [0.56, '#121315'], [0.74, '#26282C'], [0.88, '#7D8087'], [1, '#54575D']])
    + grad('slope', 0, -266, 0, 257, [[0, '#33343A'], [0.05, '#1D1E22'], [0.13, '#0A0A0C'], [0.3, '#050506'], [0.72, '#050506'], [0.88, '#0E0F11'], [1, '#1E1F23']])
    + grad('sheen', -330, 0, 330, 0, [[0, '#9A9EA5', 0], [0.12, '#9A9EA5', 0.42], [0.3, '#6E7178', 0.26], [0.62, '#6E7178', 0.05], [0.86, '#8A8D94', 0.2], [1, '#8A8D94', 0]])
    + grad('flankL', 0, -150, 0, 262, [[0, '#8A8D94', 0], [0.2, '#8A8D94', 0.55], [0.7, '#5A5D63', 0.4], [1, '#5A5D63', 0.35]])
    + grad('flankR', 0, -150, 0, 262, [[0, '#6E7178', 0], [0.45, '#6E7178', 0.2], [0.78, '#9A9EA5', 0.5], [1, '#5A5D63', 0.35]])
    + grad('lipT', -331, 0, 331, 0, [[0, '#9A9EA5'], [0.1, '#7D8087'], [0.32, '#3B3D42'], [0.6, '#1D1E21'], [0.9, '#3B3D42'], [1, '#8C9097']])
    + grad('lipL', 0, -203, 0, 203, [[0, '#9A9EA5'], [0.22, '#6B6E74'], [0.55, '#2B2D31'], [0.85, '#17181A'], [1, '#54575D']])
    + grad('lipR', 0, -203, 0, 203, [[0, '#8C9097'], [0.12, '#2B2D31'], [0.5, '#17181A'], [0.72, '#8C9097'], [0.86, '#54575D'], [1, '#9A9EA5']])
    + grad('lipB', -331, 0, 331, 0, [[0, '#54575D'], [0.2, '#26282C'], [0.5, '#4A4D53'], [0.8, '#26282C'], [1, '#9A9EA5']])
    + grad('recess', 0, 222, 0, 262, [[0, '#000000', 0.75], [0.35, '#000000', 0.25], [1, '#000000', 0]])
    + grad('fade', 0, 258, 0, 285, [[0, '#000000', 0], [1, '#000000', 1]])
    + lit('gmb', 100, [[0, '#9A9EA5'], [0.14, '#7D8087'], [0.36, '#3B3D42'], [0.55, '#17181A'], [0.78, '#2B2D31'], [0.94, '#7D8087'], [1, '#54575D']])
    + lit('gms', 82, [[0, '#75787E'], [0.5, '#4A4D53'], [1, '#6B6E74']])
    + `<radialGradient id="gmf" gradientUnits="userSpaceOnUse" cx="-18" cy="-24" r="100"><stop offset="0" stop-color="${toLum('#8CC22E', 0.185)}"/><stop offset="0.55" stop-color="${toLum('#8CC22E', 0.13)}"/><stop offset="1" stop-color="${toLum('#8CC22E', 0.06)}"/></radialGradient>`
    + grad('bar', -8, 0, 8, 0, [[0, '#4A4D53'], [0.16, '#9A9EA5'], [0.38, '#8C9097'], [0.55, '#3B3D42'], [0.8, '#6B6E74'], [1, '#1D1E21']])
    + grad('bandg', 0, -23.7, 0, 23.7, [[0, dim(C.band, 1.22)], [0.5, C.band], [1, dim(C.band, 0.8)]])
    + grad('hubg', -420, 0, 420, 0, [[0, '#000000', 0.72], [0.28, '#000000', 0.12], [0.44, '#000000', 0], [0.62, '#000000', 0.18], [1, '#000000', 0.78]])
    + '<filter id="glow" x="-80%" y="-80%" width="260%" height="260%"><feGaussianBlur stdDeviation="6"/></filter>'
    + '<clipPath id="scr"><rect x="-320" y="-192" width="640" height="384" rx="3"/></clipPath>'
    + `<clipPath id="lim"><rect x="-320" y="${-G.limeClip}" width="640" height="${2 * G.limeClip}"/></clipPath>`
    + `<clipPath id="floor"><rect x="-720" y="-275" width="1440" height="${275 + G.floor}"/></clipPath>`
    + `<clipPath id="disc"><circle r="${G.panelR}"/></clipPath>`
    + `<clipPath id="hubc"><circle cx="0" cy="${G.hub.y + G.hub.r}" r="${G.hub.r + 3}"/></clipPath>`
    + '<clipPath id="carbon"><path d="M-330 340 V233 Q-330 224 -321 224 H321 Q330 224 330 233 V340 Z"/></clipPath></defs>';
}
// pictograms, white in lime rings of radius 28 as on the car; the car's four (coolant, oil, fuel, fuel pressure) are not in the game's telemetry
const S = C.inkS, unit = (s, x) => T(s, x, 12.5, 12, { c: S });
const icon = {
  thr: `<g transform="translate(-4 -2)"><path d="M-8.5 -15 L4.5 -15 L9 9.5 L-4.5 9.5 Z" fill="${S}"/><path d="M-12 14 H12" stroke="${S}" stroke-width="3.4" stroke-linecap="round"/><g stroke="${C.edge}" stroke-width="2"><path d="M-6.8 -9.4 H5.6"/><path d="M-5.8 -4 H6.6"/><path d="M-4.9 1.4 H7.6"/></g></g>${unit('%', 15)}`,
  brk: `<g transform="translate(-4 -3)"><circle r="12.2" fill="none" stroke="${S}" stroke-width="3.6"/><circle r="4.4" fill="${S}"/><path d="M5.6 -17 A18 18 0 0 1 17 -5.6 L12 -3.9 A12.6 12.6 0 0 0 3.9 -12 Z" fill="${S}"/></g>${unit('%', 15)}`,
  lat: `<g transform="translate(0 -4)"><circle r="5.4" fill="${S}"/><path d="M-20 0 L-10 -7.4 V7.4 Z M20 0 L10 -7.4 V7.4 Z" fill="${S}"/></g>${unit('g', 0)}`,
  lon: `<g transform="translate(-6 0)"><circle r="5.4" fill="${S}"/><path d="M0 -20 L-7.4 -10 H7.4 Z M0 20 L-7.4 10 H7.4 Z" fill="${S}"/></g>${unit('g', 13)}`,
};
function twill() {                                                                    // 2x2 twill, 8 px tows as measured in ref_02: each float passes over two tows, one tow further a row
  const p = 8; let weft = '', warp = '', gap = '', lit = '';
  for (let j = 0; j < 9; j++) for (let i = -43; i < 43; i++) {
    const k = (((i + j) % 4) + 4) % 4, x = i * p, y = 222 + j * p;
    if (k === 0) { weft += `M${x + 0.5} ${y + 0.6} h${2 * p - 1} v${p - 1.2} h${-(2 * p - 1)} Z`; lit += `M${x + 1.5} ${y + 1.4} h${2 * p - 3} v2.2 h${-(2 * p - 3)} Z`; }
    if (k === 2) warp += `M${x + 0.6} ${y - p + 0.5} h${p - 1.2} v${2 * p - 1} h${-(p - 1.2)} Z`;
  }
  return `<g clip-path="url(#carbon)"><rect x="-332" y="222" width="664" height="120" fill="#030304"/><path d="${warp}" fill="#141517"/><path d="${weft}" fill="#2B2D31"/><path d="${lit}" fill="#54575D" opacity="0.7"/><rect x="-332" y="222" width="664" height="64" fill="url(#recess)"/></g>`;
}
function frameSvg() {
  let s = `<path d="${outline(0)}" fill="url(#edge)"/><path d="${outline(5)}" fill="#020203"/><path d="${outline(7)}" fill="url(#slope)"/>`;
  // the studio's reflections: along the crown and down the flanks
  const R = G.frame.R, cy = G.frame.top + R, y = (x, d) => cy - Math.sqrt((R - d) ** 2 - x * x);
  s += `<path d="M-330 ${f(y(-330, 13))} A${R - 13} ${R - 13} 0 0 1 330 ${f(y(330, 13))} L330 ${f(y(330, 21))} A${R - 21} ${R - 21} 0 0 0 -330 ${f(y(-330, 21))} Z" fill="url(#sheen)"/>`;
  s += '<path d="M-366 -150 L-352 -120 V340 H-366 Z" fill="url(#flankL)"/><path d="M366 -150 L352 -120 V340 H366 Z" fill="url(#flankR)"/>';
  s += '<path d="M-334 340 V232 Q-334 220 -322 220 H322 Q334 220 334 232 V340 Z" fill="#000"/><path d="M-333.4 340 V232 Q-333.4 220.6 -322 220.6 H322 Q333.4 220.6 333.4 232 V340" fill="none" stroke="#8C9097" stroke-width="1.3" opacity="0.8"/>' + twill();
  // the polished picture-frame lip with mitred corners, then the black step to the glass
  const l = 11;
  s += `<rect x="${-320 - l - 1.6}" y="${-192 - l - 1.6}" width="${640 + 2 * l + 3.2}" height="${384 + 2 * l + 3.2}" rx="4" fill="#010102"/>`;
  s += `<path d="M${-320 - l} ${-192 - l} H${320 + l} L320 -192 H-320 Z" fill="url(#lipT)"/><path d="M${-320 - l} ${-192 - l} V${192 + l} L-320 192 V-192 Z" fill="url(#lipL)"/><path d="M${320 + l} ${-192 - l} V${192 + l} L320 192 V-192 Z" fill="url(#lipR)"/><path d="M${-320 - l} ${192 + l} H${320 + l} L320 192 H-320 Z" fill="url(#lipB)"/>`;
  s += `<g stroke="#A2A6AC" stroke-width="1.4" stroke-linecap="round"><path d="M${-320 - l + 1} ${-192 - l + 1} L-321 -193 M${320 + l - 1} ${-192 - l + 1} L321 -193 M${320 + l - 1} ${192 + l - 1} L321 193 M${-320 - l + 1} ${192 + l - 1} L-321 193"/></g>`;
  s += '<rect x="-321.6" y="-193.6" width="643.2" height="387.2" rx="3.5" fill="#020203"/>';
  // the driver's own name engraved where the car carries JESKO: dark cut, lit lower edge
  const n = (dy, c, op) => `<g opacity="${op}">${D('TJX', 0, -228 + dy, 20, 27, { font: 'Michroma', cr: 0.75, c })}</g>`;
  return s + n(-1.2, '#000000', 1) + n(1.3, '#8C9097', 0.8) + n(0, '#0A0A0C', 1);
}
function cornersSvg(st) {
  let s = '';
  const q4 = [
    { side: -1, up: 1, v: st.thr, hi: '100', lo: '0', hp: [-236, -169], lp: [-271, -40], ic: 'thr', ip: [-275.4, -126] },
    { side: 1, up: 1, v: st.brk, hi: '100', lo: '0', hp: [236, -169], lp: [271, -40], ic: 'brk', ip: [275.4, -126] },
    { side: -1, up: -1, v: Math.min(1, Math.abs(st.glat) / 2), hi: '2', lo: '0', hp: [-272, 47], lp: [-212, 173], ic: 'lat', ip: [-275.4, 128] },
    { side: 1, up: -1, v: Math.min(1, Math.abs(st.glon) / 2), hi: '2', lo: '0', hp: [272, 47], lp: [212, 173], ic: 'lon', ip: [275.4, 128] },
  ];
  for (const q of q4) {
    for (let i = 0; i < 6; i++) {                                                     // six cells of 24 px, 9.0 to 39.9 deg off the pointer
      const a = q.side * (90 - q.up * (9 + 6.18 * i)), k = q.up > 0 ? i : 5 - i;
      s += cell(...G.corner, a - 2.55, a + 2.55, mix(C.cell, C.ink, clamp(1 - Math.abs(q.v * 5 - k), 0, 1)));
    }
    s += T(q.hi, ...q.hp, 21.5, { c: C.limeN }) + T(q.lo, ...q.lp, 21.5, { c: C.inkN });
    s += `<g transform="translate(${q.ip})"><circle r="27.7" fill="${C.edge}" stroke="${C.limeS}" stroke-width="2.9"/>${icon[q.ic]}</g>`;
  }
  return s;
}
function screenSvg(st) {
  let s = `<rect x="-320" y="-192" width="640" height="384" fill="${C.ground}"/>`;
  const p = G.pointer, h = p.half / 17.9;
  for (const sx of [-1, 1]) {
    s += `<rect x="${sx < 0 ? -320 : 240}" y="-6.6" width="80" height="13.2" fill="${C.cellS}"/>`;
    for (const y of [-11.3, 11.3]) s += `<rect x="${sx < 0 ? -320 : 240}" y="${f(y - 1.7)}" width="80" height="3.4" fill="${C.limeS}"/>`;
    // the shield traced off ref_02: a blunt chamfered back, two convex flanks and a pointed nose
    const X = d => f(p.nose + (47.3 - d) * p.len / 47.3), Y = y => f(y * h);
    const half = k => `C${X(0.2)} ${Y(-3.4 * k)} ${X(1.8)} ${Y(-6.4 * k)} ${X(4)} ${Y(-9.6 * k)} L${X(8.6)} ${Y(-15.4 * k)} C${X(10.2)} ${Y(-17.3 * k)} ${X(11.8)} ${Y(-18 * k)} ${X(14.5)} ${Y(-17.9 * k)} C${X(24)} ${Y(-17.6 * k)} ${X(38)} ${Y(-11 * k)} ${X(47.3)} 0`;
    s += `<g transform="scale(${sx} 1)"><path d="M${X(0)} 0 ${half(1)} Z M${X(0)} 0 ${half(-1)} Z" fill="${C.cell}"/><path d="M${X(1)} 0 H${X(46)}" stroke="${C.cell}" stroke-width="1.2"/></g>`;
  }
  const arc = (a0, a1) => `<path d="M${P(G.lime, a0).map(f).join(' ')} A${G.lime} ${G.lime} 0 0 1 ${P(G.lime, a1).map(f).join(' ')}" stroke="${C.limeS}" stroke-width="3.5" fill="none"/>`, g = G.limeGap;
  s += `<g clip-path="url(#lim)">${arc(90 + g, 160)}${arc(20, 90 - g)}${arc(200, 270 - g)}${arc(270 + g, 340)}</g>`;
  return s + cornersSvg(st);
}
const nose = (g) => {                                                                // the band's outline grown by g px: straight flanks, 61 px ogives
  const b = G.band, h = b.h + g, x0 = b.tip - b.nose, t = b.tip + 1.5 * g;
  return `M${f(-x0)} ${f(-h)} H${f(x0)} C${f(x0 + 30)} ${f(-h)} ${f(t - 12)} ${f(-10.2 - 0.6 * g)} ${f(t)} 0 C${f(t - 12)} ${f(10.2 + 0.6 * g)} ${f(x0 + 30)} ${f(h)} ${f(x0)} ${f(h)} H${f(-x0)} C${f(-x0 - 30)} ${f(h)} ${f(-t + 12)} ${f(10.2 + 0.6 * g)} ${f(-t)} 0 C${f(-t + 12)} ${f(-10.2 - 0.6 * g)} ${f(-x0 - 30)} ${f(-h)} ${f(-x0)} ${f(-h)} Z`;
};
const calm = (c, st) => st.limiter && lum(c) > 0.5 ? toLum(c, 0.5) : c;               // on the limiter (and 0.5 s after it) no lit ring cell is above 0.50, so the shift stays the brightest moment
// a cell's light comes up over the first 1.5 deg of its lit part, or its first pixel would stand on the cell's end as a white line (cold reviewer, 2026-12-22)
const rise = (wide, cell) => { const t = clamp(wide / Math.min(1.5, cell), 0, 1); return t * t * (3 - 2 * t); };
function coreSvg(st) {
  let s = '';
  const shift = st.rpm >= st.shift, frac = clamp(st.rpm / st.max, 0, 1), zone = st.shift / st.max;
  // the rev ring: 9 deg cells from the band's noses up to the gear's tile, with a partial leading cell
  const lo = 90, hi = 13.4, head = st.limiter ? hi : lo - frac * (lo - hi), red = lo - zone * (lo - hi);   // cells that hold or follow the shift point light lime
  for (let i = 0; i < 9; i++) {
    const from = 90 - 9 * i - 0.7, to = Math.max(hi, 90 - 9 * (i + 1) + 0.7);
    if (from - to < 1) continue;
    for (const sx of [-1, 1]) {
      const c = (x0, x1, col) => { if (x0 - x1 > 0.05) s += sx > 0 ? cell(...G.ring, x1, x0, col) : cell(...G.ring, -x0, -x1, col); };
      c(from, to, C.cell);
      if (head < from) c(from, Math.max(to, head), mix(C.cell, calm(to < red ? C.lime : C.ink, st), rise(from - Math.max(to, head), from - to)));
    }
  }
  // POWER and BOOST: ring cells at 9 deg and half cells at 4.5 deg, filling up from the foot (0) to the band
  for (const [sx, v] of [[-1, st.power], [1, st.boost]]) {
    const foot = 153, headA = foot - v * (foot - 96);
    for (const [r0, r1, step, first] of [[...G.ring, 9, 90], [...G.fine, 4.5, 99]]) for (let x = first; x < foot - 0.5; x += step) {
      const x0 = x + 0.7, x1 = Math.min(x + step, foot) - 0.7, c = (p, q, col) => { if (q - p > 0.05) s += sx > 0 ? cell(r0, r1, p, q, col) : cell(r0, r1, -q, -p, col); };
      c(x0, x1, C.cellS); if (headA < x1) c(Math.max(x0, headA), x1, mix(C.cellS, calm(C.ink, st), rise(x1 - Math.max(x0, headA), x1 - x0)));
    }
  }
  // the gear's tile and the speed's tile complete the ring; the numeral never changes, so it reads the same in every state
  const tl = G.tile, R1 = G.ring[1], ty = -Math.sqrt(R1 * R1 - tl.top * tl.top);
  s += `<path d="M${-tl.top} ${f(ty)} A${R1} ${R1} 0 0 1 ${tl.top} ${f(ty)} L${tl.bottom} ${tl.y} H${-tl.bottom} Z" fill="${C.tile}"/>` + T(st.gear, 0, -156.5, 52, { c: C.ink });
  const e0 = P(R1, 153.8), top = 115.4;
  s += `<path d="M-57 ${top} H57 L${e0.map(f).join(' ')} A${R1} ${R1} 0 0 1 ${f(-e0[0])} ${f(e0[1])} Z" fill="${C.tile}"/>`;
  // the wordmark's panel with the driven car's logo (the shared logo zone, 224 x 40)
  s += `<g clip-path="url(#disc)"><rect x="-140" y="26.4" width="280" height="52.6" fill="${C.panel}"/></g>`;
  s += mark(206, 52, 36.9);
  // labels letter by letter on the ring, as on the car
  const L = { c: C.inkS }, U = { c: C.limeS };
  s += arcText('POWER', G.label, [-107, -112.9, -119.6, -126.2, -131.9], 12, L) + arcText('(kW)', G.label, [-137, -140, -144.4, -148.3], 12, U);
  s += arcText('BOOST', G.label, [142.6, 136.8, 130.9, 125.2, 120], 12, L) + arcText('(bar)', G.label, [115, 112, 108.6, 105.6, 103.3], 12, U);
  // trip pair, speed and its unit
  s += D(String(st.tripA).padStart(3, '0'), -49, 97, 24, 22.6) + D(String(st.tripB).padStart(3, '0'), 49, 97, 24, 22.6);
  s += D(String(st.mph).padStart(3, '0'), 0, 142, 43, 39.6) + T('mph', 0, 175.5, 12, { c: C.lime, op: 1 }).replace(C.lime, C.limeS);
  // the upshift tell-tale stands where the car shows its lamps; like them it is invisible until lit
  if (shift) { const cv = 'M-25 6 L0 -18 L25 6 M-25 28 L0 4 L25 28'; s += `<g transform="translate(0 -80)" fill="none" stroke="${C.lime}" stroke-width="7" stroke-linejoin="round" stroke-linecap="round"><path d="${cv}" opacity="0.4" filter="url(#glow)"/><path d="${cv}"/></g>`; }
  s += `<path d="${nose(3)}" fill="${C.ground}"/><path d="${nose(0)}" fill="url(#bandg)"/>`;
  if (st.limiter) s += grad('rim', -190, 0, 190, 0, [[0, dim(C.lime, st.rim), 1], [0.16, dim(C.lime, st.rim), 1], [0.29, dim(C.lime, st.rim), 0], [0.71, dim(C.lime, st.rim), 0], [0.84, dim(C.lime, st.rim), 1], [1, dim(C.lime, st.rim), 1]]) + `<path d="${nose(1.5)}" fill="none" stroke="url(#rim)" stroke-width="3"/>`;   // the noses glow, the digits' part stays clear
  s += D(String(Math.round(st.rpm)).padStart(4, '0'), -4, 0, 38.8, st.rpm >= 10000 ? 31 : 34.4) + T('rpm', 88, 13.6, 12, { c: C.limeS });
  // the arrows are the shift strip: they fill from the tail over the last 8 % and stand solid at the shift; on the limiter only their heads (35 x 35 px) strobe
  const q = G.arrow, xb = q.tip - q.head, xe = xb - q.tail, fill = st.limiter ? 1 : clamp((st.rpm / st.shift - 0.92) / 0.08, 0, 1);
  const headP = `M${q.tip} 0 C${f(q.tip - 7)} -7.4 ${f(xb + 14)} -15.6 ${f(xb)} ${-q.half} V${q.half} C${f(xb + 14)} 15.6 ${f(q.tip - 7)} 7.4 ${q.tip} 0 Z`;
  const tailP = `M${f(xb + 0.4)} ${-q.t0} L${f(xe + q.ch)} ${-q.t1} L${f(xe)} ${-q.end} V${q.end} L${f(xe + q.ch)} ${q.t1} L${f(xb + 0.4)} ${q.t0} Z`;
  for (const sx of [-1, 1]) {
    s += `<g transform="scale(${sx} 1)"><path d="${tailP} ${headP}" fill="${C.limeOff}"/>`;
    if (fill > 0) {
      const x1 = xe + (q.tip - xe) * fill, id = `ar${sx < 0 ? 'l' : 'r'}`;
      s += `<clipPath id="${id}"><rect x="${f(xe - 1)}" y="-20" width="${f(x1 - xe + 1)}" height="40"/></clipPath><g clip-path="url(#${id})"><path d="${tailP}" fill="${C.lime}"/><path d="${headP}" fill="${st.limiter && !st.on ? C.strobeOff : C.lime}"/></g>`;
    }
    s += '</g>';
  }
  return s;
}
function hubSvg() {                                                                   // the airbag's stepped chrome ring in front of the recess, level
  const { y, r } = G.hub, cy = y + r, c = (d, fill) => `<circle cx="0" cy="${cy}" r="${f(r - d)}" fill="${fill}"/>`;
  return `<g clip-path="url(#floor)">${c(-3, '#000000')}${c(0, '#8C9097')}${c(3, '#3B3D42')}${c(6, '#0A0A0B')}${c(10, '#1D1E21')}${c(13, '#4A4D53')}${c(17, '#8C9097')}${c(23, '#9A9EA5')}${c(27, '#6B6E74')}${c(31, '#2B2D31')}${c(36, '#0A0A0B')}${c(41, '#54575D')}${c(43.5, '#121315')}${c(48, '#070708')}<g clip-path="url(#hubc)"><rect x="-430" y="${y - 6}" width="860" height="80" fill="url(#hubg)"/></g><rect x="-430" y="258" width="860" height="28" fill="url(#fade)"/></g>`;
}
function gmSvg(st) {
  const [x, y] = G.gm.c, r = G.gm.r, phi = Math.atan2(st.glat, 1) * 180 / Math.PI;    // the bar hangs along the felt force
  let s = `<path d="M${x + 60} ${y + 62} L${x + 150} ${y + 40} V${y + 76} L${x + 34} ${y + 92} Z" fill="#0A0A0C" stroke="#3B3D42" stroke-width="1.4"/>`;
  s += `<g transform="translate(${x} ${y})"><circle r="${r}" fill="#010102"/><circle r="${r - 1.5}" fill="url(#gmb)"/><circle r="${r - 8}" fill="#0A0A0B"/><circle r="${r - 10}" fill="url(#gmb)"/><circle r="${r - 16}" fill="#050506"/><circle r="${r - 17.5}" fill="url(#gms)"/><circle r="${r - 31}" fill="#050506"/><circle r="${r - 32.5}" fill="url(#gmf)"/>`;
  for (const g of [-1.5, -1, -0.75, -0.5, -0.25, 0, 0.25, 0.5, 0.75, 1, 1.5]) for (const o of [0, 180]) {
    const big = [0, 1].includes(Math.abs(g)), a = 180 + Math.atan(g) * 180 / Math.PI + o;
    s += `<path d="M${P(r - 30, a).map(f).join(' ')} L${P(r - (big ? 19.5 : 23.5), a).map(f).join(' ')}" stroke="#050506" stroke-width="${big ? 3.2 : 2}"/>`;
  }
  const b = r - 33.5;
  s += `<g transform="translate(2.4 4)" opacity="0.5"><rect x="-8" y="${-b + 4}" width="16" height="${2 * b - 8}" fill="#000" transform="rotate(${f(-phi)})"/></g>`;
  s += `<g transform="rotate(${f(-phi)})"><rect x="-8" y="${-b}" width="16" height="${2 * b}" rx="1.5" fill="url(#bar)"/><path d="M${-b + 5} 0 H${b - 5}" stroke="#020203" stroke-width="2"/><path d="M${-b + 1} 0 l13 -4.6 v9.2 Z M${b - 1} 0 l-13 -4.6 v9.2 Z" fill="#020203"/><circle r="10" fill="#0A0A0B"/><circle r="8.6" fill="url(#gmb)"/><circle r="4" fill="#121315"/></g></g>`;
  return { s, phi };
}
const base = { max: 8500, shift: 8200, thr: 0, brk: 0, glon: 0, limiter: false };
const states = [
  { ...base, id: '01_idle', gear: 'N', rpm: 900, mph: 0, tripA: 0, tripB: 0, power: 0, boost: 0, steer: 0, glat: 0 },
  { ...base, id: '02_mid_cruise', thr: 0.45, glon: 0.2, gear: '4', rpm: 4300, mph: 80, tripA: 12, tripB: 3, power: 0.3, boost: 0.35, steer: -6, glat: -0.15 },
  { ...base, id: '03_build_up', thr: 1, glon: 0.6, gear: '4', rpm: 7900, mph: 122, tripA: 12, tripB: 3, power: 0.85, boost: 0.8, steer: 2, glat: 0.1 },
  { ...base, id: '04_shift', thr: 1, glon: 0.5, gear: '4', rpm: 8250, mph: 127, tripA: 12, tripB: 3, power: 0.92, boost: 0.88, steer: 2, glat: 0.1 },
  { ...base, id: '05_limiter', thr: 1, glon: 0.3, gear: '5', rpm: 8500, mph: 156, tripA: 87, tripB: 41, power: 0.95, boost: 0.9, steer: 2, glat: 0.2, limiter: true, on: true, rim: 0.6 },
  { ...base, id: '05b_limiter_off', thr: 1, glon: 0.3, gear: '5', rpm: 8500, mph: 156, tripA: 87, tripB: 41, power: 0.95, boost: 0.9, steer: 2, glat: 0.2, limiter: true, on: false, rim: 0.6 },
  { ...base, id: '06_drift_braking', thr: 0, brk: 0.85, glon: -1.1, gear: '3', rpm: 5800, mph: 58, tripA: 23, tripB: 6, power: 0.2, boost: 0.25, steer: 55, glat: 1.0 },
];
const report = [];
for (const st of states) {
  if (!['02_mid_cruise'].includes(st.id)) continue; st.id += '_' + LOGO;
  const tilt = clamp(st.steer * 0.1, -4, 4), gm = gmSvg(st);
  const inner = `<g transform="translate(${G.C.join(' ')})">${metal(defs(st))}${metal(gm.s)}<g clip-path="url(#floor)"><g transform="rotate(${f(tilt)})">${metal(frameSvg())}</g></g><g transform="rotate(${f(tilt)})"><g clip-path="url(#scr)">${screenSvg(st)}</g></g>${coreSvg(st)}${metal(hubSvg())}</g>`;
  fs.writeFileSync(`${OUT}/${st.id}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><rect width="3840" height="2160" fill="#000000"/>${inner}</svg>`);
  const c = Math.cos(rad(tilt)), sn = Math.sin(rad(tilt)), F = G.frame, pts = [];
  for (let x = -F.hw + 34; x <= F.hw - 34; x += 5) pts.push([x, F.top + F.R - Math.sqrt(F.R ** 2 - x * x), 0]);
  for (const sx of [-1, 1]) pts.push([sx * (F.hw - F.r), -198, F.r], [sx * F.hw, 262, 0]);
  let b = [1e9, 1e9, -1e9, -1e9]; for (const [x, y, r] of pts) { const X = G.C[0] + x * c - y * sn, Y = G.C[1] + x * sn + y * c; b = [Math.min(b[0], X - r), Math.min(b[1], Y - r), Math.max(b[2], X + r), Math.min(G.C[1] + G.floor, Math.max(b[3], Y + r))]; }   // the level floor clip cuts the legs
  report.push(`${st.id}: tilt ${tilt.toFixed(1)}  frame x ${b[0].toFixed(1)}..${b[2].toFixed(1)}  y ${b[1].toFixed(1)}..${b[3].toFixed(1)}  ${b[0] > ENV.x0 && b[1] > ENV.y0 && b[2] < ENV.x1 && b[3] <= ENV.y1 ? 'INSIDE' : 'OUTSIDE'}  pendulum ${gm.phi.toFixed(1)} deg`);
}
report.push('static light (relative luminance): ' + ['limeS', 'inkS', 'limeN', 'inkN', 'cell', 'cellS', 'band', 'tile', 'panel', 'limeOff', 'strobeOff'].map(k => `${k} ${C[k]} ${lum(C[k]).toFixed(3)}`).join(', '));
fs.writeFileSync(`${OUT}/envelope_check.txt`, report.join('\n') + '\n'); fs.writeFileSync(`${OUT}/geom.json`, JSON.stringify(G, null, 1));
console.log(report.join('\n'));
