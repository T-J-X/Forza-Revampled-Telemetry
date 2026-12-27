// AmgMbuxClassic board v4.2: the picture of v3.9 behind real glass. The hardware (metal frame, glass, rims, wells, landscape,
// the needle's light and shadow) is one Blender still per state, laid in by under.py in linear light; this file draws what stays
// sharp and live. Flag "noframe" = the same without the outside frame. The logo is TJX's own (2026-12-22), in the car's logo zone.
import fs from 'node:fs';
const [FONTS, PLATES, LOGO, OUT, PANO, ...FLAGS] = process.argv.slice(2);
const LEAN = FLAGS.includes('lean') ? 15 : 12;
const FACE = FLAGS.includes('dim') ? 0.2 : 0.72, MKW = FACE > .5 ? 500 : 600; // v3.8: units and gauge marks are the scale's own letters
let uid = 0;
const f = n => n.toFixed(1), u = n => n.toFixed(2), clamp = (x, a, b) => Math.max(a, Math.min(b, x)), sst = (a, b, x) => { const t = clamp((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
const enc = l => { const v = l <= .0031308 ? l * 12.92 : 1.055 * Math.pow(l, 1 / 2.4) - .055; return Math.round(clamp(v, 0, 1) * 255); };
const grey = (l, t = [0.965, 0.985, 1.03]) => { const k = .2126 * t[0] + .7152 * t[1] + .0722 * t[2]; return `rgb(${t.map(c => enc(l * c / k)).join(',')})`; };
const P = (r, d) => { const a = d * Math.PI / 180; return [r * Math.sin(a), -r * Math.cos(a)]; };
const arc = (r, d0, d1) => { const [x0, y0] = P(r, d0), [x1, y1] = P(r, d1); return `M${u(x0)} ${u(y0)}A${r} ${r} 0 ${(d1 - d0) > 180 ? 1 : 0} 1 ${u(x1)} ${u(y1)}`; };
const seg = (r0, r1, d) => { const [a, b] = P(r0, d), [c, e] = P(r1, d); return `M${u(a)} ${u(b)}L${u(c)} ${u(e)}`; };
const band = (ra, rb, d0, d1) => { const [a, b] = P(rb, d0), [c, d] = P(rb, d1), [e, g] = P(ra, d1), [h, i] = P(ra, d0); return `M${u(a)} ${u(b)}A${rb} ${rb} 0 0 1 ${u(c)} ${u(d)}L${u(e)} ${u(g)}A${ra} ${ra} 0 0 0 ${u(h)} ${u(i)}Z`; };
const wedge = (r0, r1, d, w0, w1, off = 0) => { const a = d * Math.PI / 180, e = [Math.sin(a), -Math.cos(a)], n = [Math.cos(a), Math.sin(a)], q = (r, s) => `${u(e[0] * r + n[0] * s)} ${u(e[1] * r + n[1] * s)}`; return `M${q(r0, off - w0 / 2)}L${q(r0, off + w0 / 2)}L${q(r1, off + w1 / 2)}L${q(r1, off - w1 / 2)}Z`; };
const T = (txt, fam, w, size, col, x, y, anchor = 'middle', extra = '') => `<text x="${f(x)}" y="${f(y)}" font-family="${fam}" font-weight="${w}" font-size="${size}" fill="${col}" text-anchor="${anchor}" dominant-baseline="central" ${extra}>${txt}</text>`;
const IT = (txt, fam, w, size, col, x, y, extra = '') => `<g transform="translate(${f(x)} ${f(y)}) skewX(-${LEAN})">${T(txt, fam, w, size, col, 0, 0, 'middle', extra)}</g>`;
const TAB = 'font-variant-numeric="tabular-nums"';
const LINK = 1835 + 207 - (1024 * 44 / 457) * 29 / 1024;   // the foot of the logo's letters: every logo file has 29 of 1024 px clear round it
const RED = '#E3122E', REDL = '#FF2A4D', HOT = '#FF6A84', HOT1 = '#FFA6B4', LIMC = '#FFF4EC', LIVE = '#F4F5F8', LAB_DIM = '#4A4E55', AMB = '#FFB020', WARM = '#FFF3CF', WARM7 = '#CBC2A5';
const NUM = grey(FACE), FIG = grey(0.70), GMK = grey(FACE > .5 ? 0.58 : 0.198), SCL = GMK, PRT = grey(FACE > .5 ? 0.36 : 0.198), WL = FACE > .5 ? [600, 700] : [800, 900];
const SHIFT = 8439, LIM = 8700, ST1 = 0.75 * SHIFT, ST2 = 0.85 * SHIFT, ST3 = 0.93 * SHIFT;
const A0 = -130.5, A1 = 130.5, AX = 1920, AY = 1835, RING_END = 146.4, G0 = 147.2, G1 = 212.8;
const T_OUT = 198, T_MAJ = 182, T_MIN = 190, FAN0 = 192, SEC0 = 167, SEC1 = 198, LIM_GAP = 0.9, LIM_W = 6.6, LIM0 = 172;
const dS = v => A0 + (A1 - A0) * v / 220, dR = r => A0 + (A1 - A0) * r / 9000;
const OPENF = FLAGS.includes('noframe'), UNDER = PLATES;
const img = (name, x, y, w, h) => `<image href="file:///${PLATES}/${name}" x="${x}" y="${y}" width="${w}" height="${h}" preserveAspectRatio="none"/>`;
// the gauge's rod is lit from within: round, so its light falls off to both edges
const ROD = [[0, .50], [.16, .86], [.38, 1], [.62, .90], [1, .42]], scale = (hex, k) => { const c = [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16) / 255), l = v => v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4; return `rgb(${c.map(v => enc(l(v) * k)).join(',')})`; };
const rod = (id, at) => `<radialGradient id="${id}" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="209.8">${ROD.map(([t, k]) => `<stop offset="${((204.6 + 5.2 * t) / 209.8).toFixed(5)}" stop-color="${at(k)}"/>`).join('')}</radialGradient>`;
const defs = rod('rodw', k => grey(.75 * k)) + rod('rodr', k => scale('#E3122E', k)) + rod('roda', k => scale('#FFB020', k)) + `
<filter id="b2" x="-80%" y="-80%" width="260%" height="260%"><feGaussianBlur stdDeviation="2"/></filter>
<filter id="b4" x="-80%" y="-80%" width="260%" height="260%"><feGaussianBlur stdDeviation="4"/></filter>
<linearGradient id="hl" x1="0" x2="1"><stop offset="0" stop-color="${RED}" stop-opacity="0"/><stop offset="1" stop-color="${RED}"/></linearGradient>
<linearGradient id="hr" x1="1" x2="0"><stop offset="0" stop-color="${RED}" stop-opacity="0"/><stop offset="1" stop-color="${RED}"/></linearGradient>
<radialGradient id="st"><stop offset="0" stop-color="#FFF"/><stop offset=".268" stop-color="#FFF"/><stop offset=".402" stop-color="#FFF" stop-opacity=".906"/><stop offset=".536" stop-color="#FFF" stop-opacity=".735"/><stop offset=".67" stop-color="#FFF" stop-opacity=".485"/><stop offset=".84" stop-color="#FFF" stop-opacity=".22"/><stop offset="1" stop-color="#FFF" stop-opacity="0"/></radialGradient><linearGradient id="fl" x1="0" x2="1"><stop offset="0" stop-color="#FFC9D2" stop-opacity="0"/><stop offset="0.5" stop-color="#FFF"/><stop offset="1" stop-color="#FFC9D2" stop-opacity="0"/></linearGradient>
<radialGradient id="face" cx="0.42" cy="0.24" r="0.8"><stop offset="0" stop-color="#0E1F33"/><stop offset="0.4" stop-color="#081222"/><stop offset="0.8" stop-color="#03060D"/><stop offset="1" stop-color="#020409"/></radialGradient>
<radialGradient id="mid" cx="0.5" cy="0.5" r="0.5"><stop offset="0" stop-color="#000" stop-opacity="0.82"/><stop offset="0.38" stop-color="#000" stop-opacity="0.74"/><stop offset="0.78" stop-color="#000" stop-opacity="0.12"/><stop offset="1" stop-color="#000" stop-opacity="0"/></radialGradient>
<linearGradient id="mi" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="12.4" y2="4.9"><stop offset="0" stop-color="#fff" stop-opacity="0.32"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient><mask id="mim" maskUnits="userSpaceOnUse" x="-40" y="-20" width="80" height="40"><rect x="-60" y="-20" width="120" height="40" fill="url(#mi)"/></mask><linearGradient id="ml" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="${LINK}" y2="${LINK - 8}"><stop offset="0" stop-color="#fff" stop-opacity="0.34"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient><mask id="mlm" maskUnits="userSpaceOnUse" x="1780" y="1990" width="280" height="60"><rect x="1780" y="1990" width="280" height="60" fill="url(#ml)"/></mask><radialGradient id="pool"><stop offset="0" stop-color="${REDL}" stop-opacity="0.34"/><stop offset="0.45" stop-color="${RED}" stop-opacity="0.13"/><stop offset="1" stop-color="${RED}" stop-opacity="0"/></radialGradient>
<radialGradient id="rf" gradientUnits="userSpaceOnUse" cx="0" cy="8" r="196"><stop offset="0.25" stop-color="#9DB8D6" stop-opacity="0"/><stop offset="0.7" stop-color="#9DB8D6" stop-opacity="0.030"/><stop offset="1" stop-color="#A9C2DC" stop-opacity="0.085"/></radialGradient>
<linearGradient id="soft" gradientUnits="userSpaceOnUse" x1="0" y1="-46" x2="0" y2="24"><stop offset="0" stop-color="#FFF"/><stop offset="0.35" stop-color="#C4C4C4"/><stop offset="0.7" stop-color="#4A4A4A"/><stop offset="1" stop-color="#000"/></linearGradient>
<mask id="refm" maskUnits="userSpaceOnUse" x="-212" y="-212" width="424" height="424"><rect x="-212" y="-212" width="424" height="424" fill="url(#soft)"/></mask>
<clipPath id="disc"><circle r="205.5"/></clipPath>
<linearGradient id="gv" gradientUnits="userSpaceOnUse" x1="0" y1="1570" x2="0" y2="1925"><stop offset="0" stop-color="#000"/><stop offset="0.16" stop-color="#6A6A6A"/><stop offset="0.32" stop-color="#FFF"/><stop offset="0.62" stop-color="#FFF"/><stop offset="0.82" stop-color="#7A7A7A"/><stop offset="1" stop-color="#000"/></linearGradient>
<linearGradient id="gh" gradientUnits="userSpaceOnUse" x1="1580" y1="0" x2="2260" y2="0"><stop offset="0" stop-color="#000"/><stop offset="0.22" stop-color="#FFF"/><stop offset="0.78" stop-color="#FFF"/><stop offset="1" stop-color="#000"/></linearGradient>
<mask id="mv" maskUnits="userSpaceOnUse" x="1200" y="1515" width="1440" height="560"><rect x="1200" y="1515" width="1440" height="560" fill="url(#gv)"/></mask>
<mask id="mh" maskUnits="userSpaceOnUse" x="1200" y="1515" width="1440" height="560"><rect x="1200" y="1515" width="1440" height="560" fill="url(#gh)"/></mask>
<linearGradient id="ln" gradientUnits="userSpaceOnUse" x1="1668" y1="0" x2="2172" y2="0"><stop offset="0" stop-color="${grey(0.18)}" stop-opacity="0"/><stop offset="0.24" stop-color="${grey(0.18)}" stop-opacity="0.8"/><stop offset="0.5" stop-color="${grey(0.18)}"/><stop offset="0.76" stop-color="${grey(0.18)}" stop-opacity="0.8"/><stop offset="1" stop-color="${grey(0.18)}" stop-opacity="0"/></linearGradient>
<clipPath id="pg"><rect x="1733" y="1643" width="374" height="254" rx="18"/></clipPath>`;

// ---- the ring, measured on photos 01 and 02 with the ticks' circle as the ruler (four dials, v3.7): its inner edge is one circle,
// a thin line on that edge is lit all the way round, and the band outside it is lit across the top only
const RI = 206.2, RO = 211, RL = 1.35;
const HERE = new URL('.', import.meta.url).href, RP = FLAGS.includes('dim') ? 'r37d' : 'r37', HALF = 233 / (225 / 211);
const pic = n => `<image href="${HERE}${RP}/${n}.png" x="${u(-HALF)}" y="${u(-HALF)}" width="${u(2 * HALF)}" height="${u(2 * HALF)}"/>`;   // mkring.py draws them
function ring(open) { return pic(open ? 'ring_open' : 'ring_closed'); }
// ---- the clear glass over the upper half: its wall runs from the ticks to a thin bright line, and a black gap parts that line from the ring
function glass() { return `<g mask="url(#refm)"><circle r="197.6" fill="url(#rf)"/></g>` + pic('glass'); }
const fan = (step, v, lvl, r1, w) => {
  let g = ''; const n = 7, dr = (FAN0 - r1) / n;
  for (let d = A0; d <= A1 + 1e-6; d += step) {
    const on = d <= v + 1e-6, k = on ? (0.30 + 0.70 * Math.exp(-(v - d) / 26)) * lvl : 0;
    for (let i = 0; i < n; i++) { const r0 = FAN0 - i * dr, fade = Math.pow(1 - (i + 0.35) / n, 1.25);
      g += on ? `<path d="${seg(r0, r0 - dr - .3, d)}" stroke="${REDL}" stroke-opacity="${(k * Math.min(1, fade * 1.35)).toFixed(3)}" stroke-width="${((1.3 + 0.9 * k) * w).toFixed(2)}"/>`
              : `<path d="${seg(r0, r0 - dr - .3, d)}" stroke="#AFC3DA" stroke-opacity="${(0.34 * fade).toFixed(3)}" stroke-width="${w}"/>`; }
  }
  return g;
};
// the needle's red light: a crescent against the ring, a pool on the face, and the blade's own glow; all under the red zone
const halo = (v, open, lvl = 1) => {
  let g = ''; const near = d => Math.max(0, 1 - Math.abs(d - v) / 25), lim = open ? RING_END : 400, st = 1;
  for (let d = v - 25; d < v + 25; d += st) {
    if (Math.abs(d) > lim || Math.abs(d + st) > lim) continue;
    const n0 = near(d), n1 = near(d + st), nm = near(d + st / 2), _ = 0;
    const o0 = RI + .3, o1 = RI + .3, i0 = o0 - 1.6 - 5.4 * Math.pow(n0, .8), i1 = o1 - 1.6 - 5.4 * Math.pow(n1, .8);
    const q = (r, a) => P(r, a).map(u).join(' ');
    g += `<path d="M${q(o0, d)}L${q(o1, d + st + .12)}L${q(i1, d + st + .12)}L${q(i0, d)}Z" fill="${RED}" fill-opacity="${(0.95 * Math.pow(nm, .75)).toFixed(3)}"/>`
      + `<path d="M${q(211, d)}L${q(211, d + st + .12)}L${q(o1, d + st + .12)}L${q(o0, d)}Z" fill="${REDL}" fill-opacity="${(0.45 * nm).toFixed(3)}"/>`; }
  const [x, y] = P(204, v);
  return `<g clip-path="url(#disc)"><circle cx="${u(x)}" cy="${u(y)}" r="62" fill="url(#pool)" opacity="${lvl}"/></g>` + g + `<path d="${seg(104, 205, v)}" stroke="${RED}" stroke-width="8" stroke-opacity="0.5" filter="url(#b4)"/>`;
};
// the needle's point stands on the ring, as on photos 01 and 02 (r 221 to 222.5 px on all four dials): the sprite is drawn a tenth longer from the same root,
// its star has the car's size and soft edge (white to 1.6 px, half its light at 3.2, none at 6) and its level flare lies between the two photos' (.15 of light at 6 px, .05 at 15, none at 28)
const N_OUT = 209;
const needle = (v, key) => {
  let g = key ? `<path d="${seg(SEC0 - 1, SEC1 + 1, v)}" stroke="#000" stroke-width="10"/>` : '';
  g += `<g transform="rotate(${v.toFixed(3)}) scale(${(1 / K).toFixed(5)})"><image href="file:///${UNDER}/needle_red.png" x="-8" y="-230.02" width="16" height="150.59" preserveAspectRatio="none"/></g>`;
  const [x, y] = P(N_OUT - 1, v);
  return g + `<circle cx="${f(x)}" cy="${f(y)}" r="6" fill="${REDL}" opacity="0.55" filter="url(#b2)"/><circle cx="${f(x)}" cy="${f(y)}" r="5.6" fill="url(#st)"/>`
    + `<rect x="${f(x - 26)}" y="${f(y - .6)}" width="52" height="1.2" fill="url(#fl)" opacity="0.55"/>`;
};
// ---- the gauge in the ring's open bottom: four segments, filled from the left; both icons are my own drawings
const ICON = {
  fuel: c => `<g transform="translate(-32 0)"><path d="M-9 11V-8.5Q-9 -11 -6.5 -11H3.5Q6 -11 6 -8.5V11Z" fill="${c}"/><rect x="-6" y="-8" width="9" height="6.6" rx="1" fill="#05080E"/><path d="M-11 11.6H8" stroke="${c}" stroke-width="2.4"/><path d="M7 0.5H8.6Q10.4 0.5 10.4 2.4V6.2Q10.4 8 12.1 8T13.8 6.2V-4.4L9.8 -8.6" fill="none" stroke="${c}" stroke-width="2"/></g>`,
  tyre: c => `<g transform="translate(-31 0)"><rect x="-8" y="-12" width="16" height="24" rx="4.6" fill="${c}"/><g stroke="#05080E" stroke-width="1.7" fill="none"><path d="M-2.6 -11V11M2.6 -11V11"/><path d="M-8 -7.5L-4.4 -5.2M-8 -1.2L-4.4 1.1M-8 5.1L-4.4 7.4M8 -7.5L4.4 -5.2M8 -1.2L4.4 1.1M8 5.1L4.4 7.4"/></g></g>` };
function tank(kind, frac) {
  const ra = 204.6, rb = 209.8, hk = 200.7, q = (G1 - G0) / 4, on = frac > 0.005, warn = kind === 'fuel' ? on && frac < .15 : frac > .8, col = warn ? 'url(#roda)' : 'url(#rodw)', spill = warn ? AMB : grey(.75), at = G1 - (G1 - G0) * frac;
  let g = '';
  for (let i = 0; i < 4; i++) {   // from the left end, 0 or C
    const g0 = i === 0 ? 0 : i === 2 ? .55 : .3, g1 = i === 3 ? 0 : i === 1 ? .55 : .3, hi = G1 - i * q - g0, lo = G1 - (i + 1) * q + g1;
    g += `<path d="${band(ra, rb, lo, hi)}" fill="${grey(on ? .055 : .028)}"/><path d="${band(ra, ra + 1.6, lo, hi)}" fill="${grey(on ? .15 : .07)}"/>`;
    const a = Math.max(lo, at); if (on && a < hi) g += `<path d="${band(ra, rb, a, hi)}" fill="${spill}" filter="url(#b4)" opacity="0.30"/><path d="${band(ra, rb, a, hi)}" fill="${col}"/>`;
  }
  if (kind === 'tyre') g += `<path d="${band(ra, rb, G0, G0 + 5.6)}" fill="url(#rodr)" fill-opacity="${on ? 1 : .45}"/>`;
  // the hook at each end, in the light that reaches it (the hot end's is red), and the dark slot between the ring's lip and the gauge: photos 01 and 02
  const hb = ra + .38 * (rb - ra), plain = grey(on ? .15 : .07), lit = warn ? AMB : grey(.75);
  g += `<path d="${band(hk, hb, G1 - .85, G1)}" fill="${on ? lit : plain}"/><path d="${band(hk, hb, G0, G0 + .85)}" fill="${kind === 'tyre' ? '#E3122E' : frac >= 1 ? lit : plain}"${kind === 'tyre' && !on ? ' fill-opacity="0.45"' : ''}/>`;
  g += `<path d="${band(203.6, rb, G1, G1 + .9)}" fill="#000"/><path d="${band(203.6, rb, G0 - .9, G0)}" fill="#000"/>`;
  const p = on ? PRT : LAB_DIM, z = kind === 'fuel' ? ['0', '1'] : ['C', 'H'], [x0, y0] = P(185.5, G1 - .6), [x1, y1] = P(185.5, G0 + .6);
  const m = on ? GMK : LAB_DIM; g += IT(z[0], 'SN', MKW, 24, m, x0, y0) + IT(z[1], 'SN', MKW, 24, z[1] === '1' && on ? NUM : m, x1, y1);
  if (kind === 'fuel') g += IT('1/2', 'SN', MKW, 24, m, 0, 188.5);
  const c = warn ? AMB : p, foot = kind === 'fuel' ? 12.8 : 12;
  return g + `<g transform="translate(0 152)">${ICON[kind](c)}${on ? `<g transform="translate(0 ${2 * foot + 1}) scale(1 -1)"><g mask="url(#mim)">${ICON[kind](c)}</g></g>` : ''}${T(kind === 'fuel' ? 'FUEL' : 'TYRE', 'SC', WL[0], 25, p, 15, 0.6, 'middle', 'letter-spacing="1.2"')}</g>`;
}
const LW = 1024 * 44 / 457, LH = 44, LX = 1920 - LW / 2, LY = 1835 + 163;
const LOGO1 = `<image href="file:///${LOGO}" x="${u(LX)}" y="${LY}" width="${u(LW)}" height="${LH}" opacity="0.797"/>`;   // 0.60 of its own light, three times a car's logo (Lead · Design 2026-12-22 23:01 UTC)
const scene = () => `<image href="file:///${PANO}" x="1200" y="1515" width="1440" height="560"/>`;
// a label's centre radius when its box must stay `gap` clear of the ticks (Saira digits: 1 is 0.38 em, the others 0.65)
const clearR = (l, d, size, gap) => { const w = [...String(l)].reduce((a, c) => a + (c === '1' ? .38 : .65), 0) * size + .21 * .69 * size, h = .69 * size, a = d * Math.PI / 180, sx = Math.abs(Math.sin(a)), sy = Math.abs(Math.cos(a));
  for (let r = T_MAJ; r > 60; r -= .5) if (Math.hypot(r * sx + w / 2, r * sy + h / 2 * (sy > .2 ? 1 : 0)) <= T_MAJ - gap) return r; return 100; };
function gauge(cx, cy, k, o) {
  const id = `w${uid++}`, R = 205.5 * k;
  let g = '';
  let d = fan(o.fan, o.v, o.fanLvl ?? 1, o.fanEnd ?? 95, o.fanW ?? 1);
  if (o.sector) d += o.sector();
  let t = '', beds = '';
  for (const q of o.ticks) { if (o.hideFrom != null && q.d >= o.hideFrom && q.d <= o.hideTo) continue; const red = o.redFrom != null && q.d >= o.redFrom - .01, col = red ? (o.hot ? REDL : RED) : NUM, w = o.tickW ?? 1;
    d += q.m ? `<path d="${wedge(T_OUT, T_MAJ, q.d, 3.1 * w, 2.0 * w, -2.35 * w)}${wedge(T_OUT, T_MAJ, q.d, 3.1 * w, 2.0 * w, 2.35 * w)}" fill="${col}"/>` : `<path d="${wedge(T_OUT, T_MIN, q.d, 3.6 * w, 2.2 * w)}" fill="${col}"/>`; }
  for (const q of o.ticks) if (q.m) { const [x, y] = P(o.rn ?? clearR(q.l, q.d, o.size, String(q.l).length > 1 ? o.clear : -5) - (o.sector && q.l === 9 ? 11 : 0), q.d); t += IT(q.l, 'SN', o.nw ?? 400, o.size, NUM, x, y);
    // a numeral beside the needle keeps its figures clear of the needle's light: a darker bed, under the needle
    const near = Math.max(0, 1 - Math.abs(q.d - o.v) / 20), bw = [...String(q.l)].reduce((a, c) => a + (c === '1' ? .38 : .65), 0) * o.size + 4, bh = .7 * o.size; if (near > 0) beds += `<rect x="${f(x - bw / 2)}" y="${f(y - bh / 2)}" width="${f(bw)}" height="${f(bh)}" rx="6" fill="#000" opacity="${(.42 * near).toFixed(3)}" filter="url(#b4)"/>`; }
  if (o.tank) d += tank(...o.tank);
  d += beds + needle(o.v, o.hideFrom < 900) + `<g filter="url(#b2)" opacity="0.75" stroke="#000" stroke-width="3">${t.replaceAll(NUM, '#000')}</g>` + t + (o.mid ?? '');
  return g + `<g transform="translate(${cx} ${cy}) scale(${k})">${d}</g>`;
}
const ticks = (max, step, mj, fn, thousand) => { const a = []; for (let v = 0; v <= max; v += step) a.push({ d: fn(v), m: v % mj === 0, l: thousand ? v / 1000 : v }); return a; };
const sector = s => () => {
  const r = (SEC0 + SEC1) / 2, w = SEC1 - SEC0, a = dR(SHIFT), b = dR(LIM), on = s.rpm >= SHIFT, hot = on && !s.phase; let col = RED, lvl = 0.24;
  if (hot) { col = HOT; lvl = 1; } else if (on) lvl = 0.38; else if (s.rpm >= ST3) lvl = 1; else if (s.rpm >= ST2) lvl = 0.70; else if (s.rpm >= ST1) lvl = 0.42;
  const stops = hot ? [1, 1] : [.45, 1.25], p0 = b + LIM_GAP, p1 = p0 + LIM_W, ri = LIM0, ro = SEC1 - 4, lit = s.phase === 'lim_on', rm = (ri + ro) / 2;
  // the limiter's own piece, just past the limiter: dark at the shift point, white-hot on the limiter; only it strobes
  const piece = `<path d="${arc(rm, p0, p1)}" stroke="#000" stroke-width="${ro - ri + 4}" fill="none"/>` + (lit ? `<path d="${arc(rm, p0, p1)}" stroke="${LIMC}" stroke-width="${ro - ri}" fill="none" filter="url(#b2)" opacity="0.55"/>` : '')
    + `<path d="${arc(rm, p0, p1)}" stroke="${lit ? LIMC : RED}" stroke-opacity="${lit ? 1 : 0.10}" stroke-width="${ro - ri}" fill="none"/>`;
  return `<radialGradient id="sec" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="${SEC1}"><stop offset="${(SEC0 / SEC1).toFixed(4)}" stop-color="${hot ? HOT : col}" stop-opacity="${(lvl * stops[0]).toFixed(3)}"/><stop offset="1" stop-color="${hot ? HOT1 : col}" stop-opacity="${Math.min(1, lvl * stops[1]).toFixed(3)}"/></radialGradient><path d="${arc(r, a, b)}" stroke="#0A0206" stroke-width="${w}" fill="none"/>${hot ? `<path d="${arc(r, a, b)}" stroke="${HOT}" stroke-width="${w}" fill="none" filter="url(#b4)" opacity="0.7"/>` : ''}<path d="${arc(r, a, b)}" stroke="url(#sec)" stroke-width="${w}" fill="none"/>${piece}<path d="${arc(SEC1 - 1.5, a, dR(9000))}" stroke="${on ? REDL : RED}" stroke-width="3" fill="none"/>`;
};
const rev = s => { const on = s.rpm >= SHIFT; return { v: dR(s.rpm), sector: sector(s), redFrom: dR(SHIFT), hot: on, fanLvl: s.phase ? 0.6 : 1, hideFrom: on ? dR(SHIFT) : 999, hideTo: s.phase ? dR(LIM) + LIM_GAP + LIM_W - 0.1 : dR(LIM) }; };
const OPEN = FLAGS.includes('open');
const line = (y, dy) => { const e = y + dy; return `<path d="M${AX - 238} ${y + dy * .72}C${AX - 214} ${y + dy * .14} ${AX - 190} ${y} ${AX - 150} ${y}L${AX + 150} ${y}C${AX + 190} ${y} ${AX + 214} ${y + dy * .14} ${AX + 238} ${y + dy * .72}" fill="none" stroke="url(#ln)" stroke-width="2"/>`; };
function page(s) {
  let g = line(AY - 173, -30) + line(AY + 60, 32);
  g += T(s.trip ? 'TRIP' : 'MENU', 'SC', WL[0], 25, PRT, AX, AY - (OPEN ? 198 : 171), 'middle', 'letter-spacing="2.2"');
  if (s.trip) {
    g += T(s.dist, 'SS', 600, 58, FIG, AX, AY - 104, 'middle', TAB) + T(s.unit, 'SC', WL[1], 27, PRT, AX, AY - 57);
    g += `<rect x="${AX - 158}" y="${AY - 58}" width="126" height="2" fill="url(#hl)"/><rect x="${AX + 32}" y="${AY - 58}" width="126" height="2" fill="url(#hr)"/>`;
    [[s.time, 'drive time', -119], [s.avg, `avg ${s.vunit}`, 0], [s.peak, `peak ${s.punit}`, 119]].forEach(([v, l, x]) => {
      g += T(v, 'SS', 600, 31, FIG, AX + x, AY - 5, 'middle', TAB) + T(l, 'SC', WL[0], 24, PRT, AX + x, AY + 31, 'middle', 'letter-spacing="0.3"'); });
  } else ['Engine data', 'Tyres', 'G-force', 'Trip', 'Settings'].forEach((m, i) => { const y = AY - 108 + i * 35, sel = i === 3; if (sel) g += `<rect x="1748" y="${y - 16}" width="344" height="32" rx="8" fill="${RED}" fill-opacity="0.22" stroke="${RED}" stroke-width="1.5"/>`; g += T(m, 'SC', sel ? 700 : WL[0], sel ? 28 : 26, sel ? LIVE : PRT, AX, y, 'middle', 'letter-spacing="0.4"'); });
  return g;
}
const UP = FLAGS.includes('unit'), LBL = FLAGS.includes('label'), GEAR_Y = -12 + (LBL ? 2 : 0), UNIT_Y = UP ? -92 : 78, LBL_Y = 76, BAR_Y = LBL ? 101 : 98;
// the gear in the dial's own letters: Saira 600, leaning like the scale (MODERN.md, 2026-12-23); a 10 is smaller and set .04 em closer, so that its corners stay off the needle
const gearFig = (t, one, two, y) => t.length > 1 ? IT(t, 'SN', 600, two, LIVE, -.02 * two, y, `letter-spacing="${(-.04 * two).toFixed(2)}"`) : IT(t, 'SN', 600, one, LIVE, 0, y);
const K = 225 / 211, LC = [1486, 1790], RC = [2354, 1790];
function cluster(s) {
  let g = (OPEN ? page(s) : '') + gauge(...LC, K, { v: dS(s.speed), ticks: ticks(220, 10, 20, dS), fan: 261 / 110, rn: 153, size: 27.5, tank: ['fuel', s.fuel],
    mid: IT(s.speed, 'SN', 400, 92, LIVE, 0, -6) + IT('mph', 'SN', MKW, 22, SCL, 0, 54) });
  g += gauge(...RC, K, { ...rev(s), ticks: ticks(9000, 500, 1000, dR, true), fan: 2.9, rn: 153, size: 30.5, tank: ['tyre', s.temp],
    mid: gearFig(s.gear, 165, 146, GEAR_Y) + IT('x1000/min', 'SN', MKW, 22, SCL, 0, UNIT_Y) + (LBL ? IT('gear', 'SN', MKW, 22, SCL, 0, LBL_Y) : '') + (s.rpm >= SHIFT ? `<rect x="-40" y="${BAR_Y}" width="80" height="20" rx="5" fill="${s.phase ? WARM7 : WARM}"/>` : '') });
  if (!OPEN) g += page(s);
  ['P', 'R', 'N', 'D'].forEach((l, i) => { const on = l === s.sel2; g += T(l, 'SC', on ? 800 : WL[1], on ? 42 : 33, on ? LIVE : PRT, AX - 99 + i * 66, 1959); });
  g += `<rect x="${AX - 190}" y="1958" width="40" height="2" fill="url(#hl)"/><rect x="${AX + 150}" y="1958" width="40" height="2" fill="url(#hr)"/>`;
  return `<image href="file:///${UNDER}/under_${s.key}${OPENF ? '_open' : ''}.png" x="1200" y="1515" width="1440" height="560"/>` + g + LOGO1;   // TJX's own logo has no mirror image, as the driver's name has none; a car's logo keeps its own (Lead · Design, 2026-12-23 01:23 UTC)
}
// ---- the compact layout: 1200 x 540 about (0, 0), the twin dials alone; every figure at least 42 units tall, speed 84, gear 168
const KC = 240 / 211, CX = 330;
function compact(s) {
  const pic = `<image href="file:///${PANO}" x="-600" y="-270" width="1200" height="540" preserveAspectRatio="xMidYMid slice"/>`;
  const f2 = n => n / KC;   // a size in box units, inside the scaled dial
  let g = gauge(-CX, 0, KC, { scene: pic, v: dS(s.speed), ticks: ticks(220, 20, 60, dS), fan: 261 / 55, fanW: 2.3, fanEnd: 112, clear: 4, size: f2(60), nw: 500, tickW: 1.35, needleIn: 100,
    mid: IT(s.speed, 'SN', 400, f2(122), LIVE, 0, f2(56)) + IT('mph', 'SS', 600, f2(60), SCL, 0, f2(-46)) });
  g += gauge(CX, 0, KC, { ...rev(s), scene: pic, ticks: ticks(9000, 500, 1000, dR, true), fan: 5.8, fanW: 2.3, fanEnd: 112, clear: 4, size: f2(60), nw: 500, tickW: 1.35, needleIn: 100,
    mid: gearFig(s.gear, f2(235), f2(208), f2(-8)) + (s.rpm >= SHIFT ? `<rect x="${f2(-60)}" y="${f2(106)}" width="${f2(120)}" height="${f2(28)}" rx="${f2(7)}" fill="${s.phase ? WARM7 : WARM}"/>` : '') });
  return g + `<image href="file:///${LOGO}" x="-190" y="206" width="380" height="47.5" opacity="0.56"/>`;
}
const D = { unit: 'mi', vunit: 'mph', punit: 'hp', trip: true, sel2: 'D', phase: '' };
const S = {
  '01_rest':        { ...D, rpm: 900,  gear: 'N', speed: 0,   trip: false, sel2: 'N', temp: 0.3,  fuel: 0.92 },
  '01b_rest_trip':  { ...D, rpm: 900,  gear: 'N', speed: 0,   sel2: 'N', temp: 0.42, fuel: 0.71, dist: '12.4', time: '11:38', avg: '64', peak: '612' },
  '02_cruise':      { ...D, rpm: 5200, gear: '4', speed: 118, temp: 0.55, fuel: 0.74, dist: '8.7',  time: '7:52',  avg: '66', peak: '598' },
  '02b_nodata':     { ...D, rpm: 5200, gear: '4', speed: 118, temp: 0,    fuel: 0,    dist: '124.6', time: '1:52:08', avg: '67', peak: '1,234' },
  '03a_stage1':     { ...D, rpm: 6600, gear: '4', speed: 124, temp: 0.62, fuel: 0.62, dist: '8.9',  time: '7:58',  avg: '66', peak: '598' },
  '03b_stage2':     { ...D, rpm: 7400, gear: '4', speed: 132, temp: 0.64, fuel: 0.61, dist: '9.0',  time: '8:03',  avg: '67', peak: '601' },
  '03c_stage3':     { ...D, rpm: 7900, gear: '4', speed: 139, temp: 0.66, fuel: 0.6,  dist: '9.1',  time: '8:06',  avg: '67', peak: '604' },
  '04_shift':       { ...D, rpm: 8450, gear: '4', speed: 146, temp: 0.7,  fuel: 0.55, dist: '9.2',  time: '8:08',  avg: '68', peak: '612' },
  '05_limiter_on':  { ...D, rpm: 8700, phase: 'lim_on',  gear: '4', speed: 152, temp: 0.72, fuel: 0.54, dist: '9.3', time: '8:11', avg: '68', peak: '612' },
  '06_limiter_off': { ...D, rpm: 8700, phase: 'lim_off', gear: '4', speed: 152, temp: 0.72, fuel: 0.54, dist: '9.3', time: '8:11', avg: '68', peak: '612' },
  '07_braking':     { ...D, rpm: 7100, gear: '3', speed: 74,  temp: 0.86, fuel: 0.12, dist: '9.6', time: '8:20', avg: '69', peak: '612' },
};
S['09_wide'] = { ...S['02_cruise'], speed: 208 };
S['10_tenth'] = { ...S['02_cruise'], rpm: 5900, gear: '10', speed: 168 };
if (FLAGS.includes('rv')) { const T0 = { ...D, dist: '8.7', time: '7:52', avg: '66', peak: '598', temp: 0, fuel: 0 };   // the code's own review states
  for (const k of Object.keys(S)) delete S[k];
  Object.assign(S, { rv_01_idle: { ...T0, rpm: 900, gear: 'N', speed: 0, trip: false, sel2: 'N' }, rv_02_mid_cruise: { ...T0, rpm: 5200, gear: '4', speed: 118 },
    rv_h1_shift_held: { ...T0, rpm: 8500, gear: '5', speed: 149 }, rv_03_redline_strobe: { ...T0, rpm: 8680, phase: 'lim_on', gear: '5', speed: 152 }, rv_04_drift_braking: { ...T0, rpm: 7100, gear: '3', speed: 74 },
    rv_race_02_mid_cruise: { ...T0, rpm: 5200, gear: '4', speed: 118, temp: 0.625, fuel: 0.731 }, rv_race_04_drift_braking: { ...T0, rpm: 7100, gear: '3', speed: 74, temp: 0.917, fuel: 0.710 } }); }
{ const e = { ...S['02_cruise'], rpm: 4300, gear: '8', speed: 171 }; for (const k of Object.keys(S)) delete S[k]; S['08_eighth'] = e; }
for (const [k, s] of Object.entries(S)) s.key = k;
fs.mkdirSync(OUT, { recursive: true }); fs.writeFileSync(`${OUT}/states.json`, JSON.stringify(Object.fromEntries(Object.entries(S).map(([k, s]) => [k, [dS(s.speed), dR(s.rpm), s.phase ? 0.6 : 1]]))));
const face = (n, p, w, s = '') => `@font-face{font-family:${n};src:url('file:///${FONTS}/${p}');font-weight:${w};${s}}`;
const css = [face('MI', 'michroma/Michroma-Regular.ttf', 400), face('SN', 'saira/Saira%5Bwdth,wght%5D.ttf', '100 900', 'font-stretch:50% 125%;'), face('SS', 'saira-semi-condensed/SairaSemiCondensed-Medium.ttf', 500), face('SS', 'saira-semi-condensed/SairaSemiCondensed-SemiBold.ttf', 600), face('SC', 'saira-condensed/SairaCondensed-Light.ttf', 300), face('SC', 'saira-condensed/SairaCondensed-Medium.ttf', 500), face('SC', 'saira-condensed/SairaCondensed-SemiBold.ttf', 600), face('SC', 'saira-condensed/SairaCondensed-Bold.ttf', 700), face('SC', 'saira-condensed/SairaCondensed-ExtraBold.ttf', 800), face('SC', 'saira-condensed/SairaCondensed-Black.ttf', 900)].join('');
fs.mkdirSync(OUT, { recursive: true });
const html = body => `<!doctype html><html><head><meta charset="utf-8"><style>${css}html,body{margin:0;background:#000}</style></head><body><svg xmlns="http://www.w3.org/2000/svg" width="1440" height="560" viewBox="1200 1515 1440 560" style="display:block"><rect width="3840" height="2160" fill="#000"/><defs>${defs}</defs>${body}</svg></body></html>`;
for (const [k, s] of Object.entries(S)) fs.writeFileSync(`${OUT}/${k}${OPENF ? '_open' : ''}.html`, html(cluster(s)));
if (S['02_cruise']) { const k = '02_cruise'; fs.writeFileSync(`${OUT}/clear${OPENF ? '_open' : ''}.html`, html(cluster(S[k])).replace('/under_', '/clear_').replace('<rect width="3840" height="2160" fill="#000"/>', '').replace('background:#000', 'background:transparent')); }
console.log('ok', Object.keys(S).length);
