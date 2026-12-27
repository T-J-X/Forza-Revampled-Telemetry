// ZNismoSport board R5 (cockpit view, 3840 x 2160). Scratch tool, not a repo file.
// Every size comes from ref_01 (pods, in R = the ring's outer radius) and ref_15 (screen, in D = the dark disc's radius).
// usage: node zn_board_r5.mjs OUTDIR [needle=orange|white|green face=black|white lamp=pink|white|amber|blue logo=<brand key> zone=both|brand|name units=us|eu hw=<housing.png> spill=<ring light.png> glass=none]
import { writeFileSync, readFileSync, mkdirSync } from 'node:fs';
const OUT = process.argv[2] || '.', opt = Object.fromEntries(process.argv.slice(3).map((a) => a.split('=')));
const HERE = 'D:/FH6/dashes/z_nismo_sport/boards/r5', REPO = 'C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-z-nismo-sport-98858e';
mkdirSync(OUT, { recursive: true });
const b64 = (p) => `data:image/png;base64,${readFileSync(p).toString('base64')}`;
const US = (opt.units || 'us') === 'us'; // mph, psi and hp (TJX drives in mph); eu: km/h, x100 kPa and kW
const NEEDLE = { orange: ['#FF9654', '#F0793A'], white: ['#D9D9D6', '#A9A9A6'], green: ['#7BD88A', '#3FA653'], black: ['#2A2A2C', '#0A0A0B'] }[opt.needle === 'white' && opt.face === 'white' ? 'black' : opt.needle || 'orange'];
const FACE = opt.face || 'black', INK = FACE === 'white' ? '#0B0B0C' : '#BCBCBC', INK2 = FACE === 'white' ? '#1C1C1E' : '#7C7C7C';
const HUE = { pink: 0, white: 1, amber: 2, blue: 3 }[opt.lamp || 'pink'];
const f = (n) => (+n).toFixed(2), rad = (d) => d * Math.PI / 180;
const pol = (cx, cy, r, a) => [cx + r * Math.sin(rad(a)), cy - r * Math.cos(rad(a))], P = (...q) => pol(...q).map(f).join(' ');
const T = (x, y, cap, s, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'NS'}" font-weight="${o.w || 560}" font-size="${f(cap / (o.ratio || .714))}" fill="${o.fill || '#BCBCBC'}" text-anchor="${o.a || 'middle'}"${o.st ? ` style="font-stretch:${o.st}%"` : ''}${o.ls ? ` letter-spacing="${o.ls}"` : ''}>${s}</text>`;
const TC = (x, y, cap, s, o = {}) => T(x, y + cap / 2, cap, s, o); // centred on y by the height of the capitals
function band(cx, cy, r0, r1, a0, a1, fill, x = '') {
  if (a1 - a0 < .05) return ''; const l = a1 - a0 > 180 ? 1 : 0;
  return `<path d="M${P(cx, cy, r1, a0)} A${f(r1)} ${f(r1)} 0 ${l} 1 ${P(cx, cy, r1, a1)} L${P(cx, cy, r0, a1)} A${f(r0)} ${f(r0)} 0 ${l} 0 ${P(cx, cy, r0, a0)} Z" fill="${fill}" ${x}/>`;
}
const arc = (cx, cy, r, a0, a1, col, w, x = '') => a1 - a0 < .05 ? '' : `<path d="M${P(cx, cy, r, a0)} A${f(r)} ${f(r)} 0 ${a1 - a0 > 180 ? 1 : 0} 1 ${P(cx, cy, r, a1)}" fill="none" stroke="${col}" stroke-width="${w}" ${x}/>`;
const ray = (cx, cy, r0, r1, a, col, w, x = '') => { const [p, q] = pol(cx, cy, r0, a), [s, t] = pol(cx, cy, r1, a); return `<line x1="${f(p)}" y1="${f(q)}" x2="${f(s)}" y2="${f(t)}" stroke="${col}" stroke-width="${f(w)}" ${x}/>`; };

// ------------------------------------------------------------------ pods (ref_01)
const R = 78, PY = 1611, PX = [1708, 1920, 2132];
const SWEEP = (t) => -135 + 225 * t;
// a face: n long marks apart, sub short ones between them; labels at t = 0 to 1 along the sweep; `big` = the same face with doubled figures for a strong car.
// Below zero the boost face never doubles: no engine draws more than one atmosphere.
const steps = (n, list) => list.map((l, k) => [l, k / n]).filter((l) => l[0] !== '');
const FACES = (big) => { const k = big ? 2 : 1, g = (v) => (v * k).toFixed(1), Z = 3 / 7; return [
  US ? { name: 'BOOST', unit: 'psi', n: 7, sub: 2, lab: steps(7, ['-15', '-10', '', '0', '', 10 * k, '', 20 * k]), arcs: [[0, 1 / 7], [5 / 7, 1]], ux: -.022, uy: -.285, v: (s) => { const p = s.boost * 14.504; return p < 0 ? Z * (1 + p / 15) : Z + (1 - Z) * p / (20 * k); } }
    : { name: 'BOOST', unit: 'x100kPa', n: 5, sub: 5, lab: steps(5, ['-1.0', '-0.5', '0', g(.5), g(1), g(1.5)]), arcs: [[0, .2], [.6, 1]], ux: -.022, uy: -.297, v: (s) => s.boost < 0 ? .4 * (1 + s.boost) : .4 + .6 * s.boost / (1.5 * k) },
  US ? { name: 'POWER', unit: 'x100hp', n: 6, sub: 4, lab: steps(6, [0, 1, 2, 3, 4, 5, 6].map((v) => v * k)), arcs: [[.5, 1]], ux: .012, uy: -.262, v: (s) => s.power * 1.341 / (6 * k) }
    : { name: 'POWER', unit: 'x100kW', n: 4, sub: 4, lab: steps(4, [0, 1, 2, 3, 4].map((v) => v * k)), arcs: [[.5, 1]], ux: .012, uy: -.272, v: (s) => s.power / (4 * k) },
  { name: 'G', unit: 'x1g', n: 3, sub: 5, lab: steps(3, ['0', g(.5), g(1), g(1.5)]), arcs: [[2 / 3, 1]], ux: .0, uy: -.272, v: (s) => s.g / (1.5 * k) },
]; };
const wide = (t) => [...String(t)].reduce((w, c) => w + (c === '.' ? .040 : c === '-' ? .050 : .079), 0); // a label's width in R
function pod(i, st) {
  const p = FACES(st.big)[i], cx = PX[i], cy = PY; let s = '';
  for (const [a, b] of p.arcs) s += arc(cx, cy, .626 * R, SWEEP(a) - .6, SWEEP(b) + .6, INK, .014 * R);
  for (let k = 0; k <= p.n * p.sub; k++) { const long = k % p.sub === 0; if (i === 0 && k > 0 && k < p.sub) continue; s += ray(cx, cy, (long ? .523 : .562) * R, .632 * R, SWEEP(k / (p.n * p.sub)), INK, (long ? .031 : .017) * R); }
  for (const [t, at] of p.lab) { const q = rad(SWEEP(at)), [c, n] = [Math.abs(Math.cos(q)), Math.abs(Math.sin(q))], r = .523 - (n * wide(t) + c * .110) / 2 - .028 * n; s += TC(cx + r * Math.sin(q) * R, cy - r * Math.cos(q) * R, .110 * R, t, { fill: INK, w: 600, st: 88 }); } // the label ends a hair inside its mark, as on ref_01
  s += TC(cx + p.ux * R, cy + p.uy * R, .082 * R, p.unit, { fill: INK, w: 560, st: 82 });
  s += TC(cx + .308 * R, cy + .345 * R, .076 * R, p.name, { fill: INK2, w: 560, ls: .3, st: 92 });
  if (i === 0) { // the turbocharger sign of the real pod
    const x = cx + (US ? .335 : .405) * R, y = cy + (US ? .175 : -.150) * R; s += `<g stroke="${INK}" fill="none" stroke-width="1.15"><circle cx="${f(x)}" cy="${f(y)}" r="3.7"/><path d="M${f(x - 6.8)} ${f(y - 4.4)} H${f(x + 1.2)} M${f(x - 6.8)} ${f(y - 2.2)} H${f(x - 3.4)} M${f(x - 1.2)} ${f(y + 4.4)} H${f(x + 6.8)} M${f(x + 3.4)} ${f(y + 2.2)} H${f(x + 6.8)}"/></g>`;
    for (let q = 0; q < 6; q++) s += ray(x, y, .5, 2.9, q * 60 + 15, INK, .9);
  }
  // needle: a flat bar with square ends, 0.571 R out, 0.226 R back, 5 px wide in a light orange, so that it reads 2:1 at the glance (Lead . Design, 22:19), its soft shadow on the face
  const a = SWEEP(Math.max(0, Math.min(1, p.v(st)))), w = 5, bar = (r0, r1, hw, dx, dy, fill, x = '') => { const [ux, uy] = [Math.sin(rad(a)), -Math.cos(rad(a))], q = (r, h) => `${f(cx + dx + ux * r - uy * h)} ${f(cy + dy + uy * r + ux * h)}`; return `<path d="M${q(r0, -hw)} L${q(r1, -hw)} L${q(r1, hw)} L${q(r0, hw)} Z" fill="${fill}" ${x}/>`; };
  s += bar(-.220 * R, .556 * R, w * .62, 2.2, 3.4, '#000', 'filter="url(#soft)" fill-opacity=".75"');
  s += bar(-.220 * R, .556 * R, w / 2, 0, 0, NEEDLE[1]) + bar(-.220 * R, .556 * R, w * .36, 0, 0, NEEDLE[0]);
  return s;
}
// ------------------------------------------------------------------ the dial (ref_15): 0 to 2 squeezed, 2 at 6 o'clock, 7 at noon
const CX = 1920, CY = 1893, D = 148, SHIFT = 7000, LIMIT = 8000, END = 8500;
const A = (rpm) => rpm <= 2000 ? 126 + 27 * rpm / 1000 : 180 + 36 * (rpm - 2000) / 1000;
const LAMP = ['', 'url(#toWhite)', 'url(#toAmber)', 'url(#toWhite)'][HUE], GLOW = HUE === 3 ? 'url(#toBlue)' : LAMP; // blue = the standard Z (ref_02): white ring, blue flare
function dial(st, lv) {
  const a = A(Math.min(st.rpm, END)), a0 = A(0), aE = A(END), aS = A(SHIFT); let s = '';
  const img = (o, clip = '', lamp = LAMP) => `<g ${clip}><image href="${RING}" x="${CX - 200}" y="${CY - 200}" width="400" height="400" opacity="${o}" ${lamp ? `filter="${lamp}"` : ''}/></g>`; // at the shift and on the limiter the live part burns red in every light
  s += `<image href="${FLARE}" x="${CX - 450}" y="${CY - 150}" width="900" height="300" ${GLOW ? `filter="${GLOW}"` : ''}/>`;
  s += img(.46) + `<mask id="lit" maskUnits="userSpaceOnUse" x="${CX - 210}" y="${CY - 210}" width="420" height="420"><path d="M${CX} ${CY} L${P(CX, CY, 260, a0 + 3)} A260 260 0 ${a - a0 > 186 ? 1 : 0} 1 ${P(CX, CY, 260, a - 1.5)} Z" fill="#fff" filter="url(#ends)"/></mask>` + img(lv.ring, 'mask="url(#lit)"', lv.allRed ? '' : LAMP);
  if (lv.over) s += `<g filter="url(#hot)" opacity="${lv.over}">${arc(CX, CY, D * 1.018, a0, a, '#FF6A92', 4)}</g>`;
  // the red zone, from the shift to the end tick as on the car (ref_02, ref_15): red grooves that fade inwards, dark until they mean something
  // the full light ends at the limiter, past it 0.4 of it (RL15's exception, Lead . Design 22:19): so the scale marks the limiter
  const red = lv.red, RG = [1, 1, .97, .92, .80, .58, .38, .22], aL = A(LIMIT), RZ = [[aS, aL, 1], [aL, aE, .4]];
  for (const [b0, b1, m] of RZ) s += band(CX, CY, .893 * D, .988 * D, b0, b1, '#7E0A12', `fill-opacity="${f(.8 * red * m)}"`) + band(CX, CY, .826 * D, .893 * D, b0, b1, '#4A060B', `fill-opacity="${f(.6 * red * m)}"`);
  // eight fine grooves; white up to the needle, the three outer ones brightest
  for (let k = 0; k < 8; k++) {
    const r = (.978 - k * .0205) * D, lit = [.86, .80, .70, .50, .36, .25, .16, .10][k] * lv.groove;
    s += arc(CX, CY, r, a0, aE, '#3B3536', .9, `stroke-opacity="${f(.95 - k * .09)}"`);
    for (const [b0, b1, m] of RZ) s += arc(CX, CY, r, b0, b1, '#F0212B', 2.1, `stroke-opacity="${f(red * RG[k] * m)}"`);
    s += arc(CX, CY, r, a0, Math.min(a, aS), '#F1F1F4', 1.7, `stroke-opacity="${f(lit)}"`);
  }
  s += band(CX, CY, .83 * D, .90 * D, a0, Math.min(a, aS), '#DCDCE4', `fill-opacity="${f(.05 * lv.groove)}"`);
  for (let q = 0; q <= 17; q++) { const long = q % 2 === 0, an = A(q * 500), w = (long ? .032 : .021) * D; s += ray(CX, CY, (long ? .872 : .914) * D, .994 * D, an, '#000', w + 3) + ray(CX, CY, (long ? .878 : .920) * D, .992 * D, an, TICK, w); }
  for (let k = 0; k <= 8; k++) { const [x, y] = pol(CX, CY, .795 * D, A(k * 1000)); s += `<g stroke="#000" stroke-width="3" paint-order="stroke">${TC(x, y, .131 * D, k, { fill: TICK, w: 600 })}</g>`; }
  s += TC(CX, CY + .48 * D, .052 * D, 'x1000r/min', { fill: '#7C7C7C', w: 500 });
  return s;
}
const TICK = '#BCBCBC';
// The driven car's logo stands where the car has its chrome Z, in the same chrome, in front of the needle (Lead . Design, 2026-12-22); the name stands where the car has "nismo".
// logo=<brand key of assets/logos>, zone=both|brand|name (the three modes of the shared logo zone)
// Without logo= the zone holds TJX's own white pearl logo in its own colours, as every board and review picture does (TJX, 2026-12-22 21:52); then no second TJX stands at the name's place.
const OWN = !opt.logo, ZONE = opt.zone || (OWN ? 'brand' : 'both'), EW = 150, EH = 44;
// letters under 8 px high there (BAC, Hennessey, Radical, Apollo): the first word of the maker's own wordmark, cut out by its columns
const SHORT = { bac: [0, 415, 0, 111], hennessey: [0, 1743, 0, 132], radical: [0, 1490, 0, 159], apollo: [0, 1533, 0, 183] }[opt.logo]; // its box in the thin file: the bold one closes C and S at this size
const LF = OWN ? 'D:/FH6/shared/logos/tjx/tjx_dial.png' : `${REPO}/assets/logos/${opt.logo}_${SHORT ? 'mono' : 'dial'}.png`, LP = readFileSync(LF), LF0 = LP.readUInt32BE(16), LH0 = LP.readUInt32BE(20), VB = SHORT ? [SHORT[0] - 8, SHORT[2] - 8, SHORT[1] - SHORT[0] + 16, SHORT[3] - SHORT[2] + 16] : [0, 0, LF0, LH0], MX = SHORT ? 8 : 29, LS = [VB[2], VB[3]], LK = Math.min(EW / (LS[0] - 2 * MX), (SHORT ? 20 : EH) / (LS[1] - 2 * MX)), LB = [LS[0] * LK, LS[1] * LK];
const word = (cx, cy, size, x, y, fill, extra = '') => `<text x="${f(cx + size / 30 + x)}" y="${f(cy + .383 * size + y)}" text-anchor="middle" font-family="MIC" font-size="${size}" letter-spacing="${f(-size / 60)}" transform="translate(${cx} ${f(cy)}) skewX(-14) translate(${-cx} ${f(-cy)})" fill="${fill}" ${extra}>TJX</text>`;
function nameplate() { return ZONE === 'both' ? word(CX, CY - .584 * D, 19, 0, 0, TICK, `stroke="${TICK}" stroke-width=".7"`) : ''; }
function emblem() {
  if (ZONE === 'name') return word(CX, CY, 30, 0, 30, '#000', 'filter="url(#soft4)" fill-opacity=".55"') + word(CX, CY, 30, 0, 0, '#050506', 'stroke="#050506" stroke-width="4.5" stroke-linejoin="round"') + word(CX, CY, 30, 0, -.8, '#A8A8AE', 'stroke="#A8A8AE" stroke-width=".9"') + word(CX, CY, 30, 0, .3, 'url(#chrome)', 'stroke="url(#chrome)" stroke-width=".9"');
  const x = CX - LB[0] / 2, y = CY - LB[1] / 2, im = `<svg x="${f(x)}" y="${f(y)}" width="${f(LB[0])}" height="${f(LB[1])}" viewBox="${VB.join(' ')}" preserveAspectRatio="none"><image href="${LOGO}" width="${LF0}" height="${LH0}"/></svg>`, h = Math.min(EH, (LS[1] - 2 * MX) * LK), fat = SHORT ? `<g filter="url(#fat)">${im}</g>` : im;
  if (OWN) return `<g filter="url(#rim)">${im}</g><g filter="url(#dim)">${im}</g>`;
  return `<g filter="url(#fall)" opacity=".5" transform="translate(0 ${f(14 + h * .55)})">${fat}</g><g filter="url(#rim)">${fat}</g><mask id="lm" maskUnits="userSpaceOnUse" x="${f(x)}" y="${f(y)}" width="${f(LB[0])}" height="${f(LB[1])}">${fat}</mask><g mask="url(#lm)"><rect x="${f(x)}" y="${f(CY - h / 2)}" width="${f(LB[0])}" height="${f(h)}" fill="url(#chrome2)"/></g>`;
}
function needle(st, lv) { // 0.30 to 0.95 D, no hub, no tail, 6 px in the middle and 8 at the rim with a lighter core (Lead . Design, 22:19), fading towards the centre
  const a = A(Math.min(st.rpm, END)), u = [Math.sin(rad(a)), -Math.cos(rad(a))], q = (r, h) => `${f(CX + u[0] * r - u[1] * h)} ${f(CY + u[1] * r + u[0] * h)}`;
  const shape = (g, m = 1) => `M${q(.30 * D, -2.4 * m - g)} L${q(.955 * D, -4.1 * m - g)} L${q(.955 * D, 4.1 * m + g)} L${q(.30 * D, 2.4 * m + g)} Z`, [x0, y0] = pol(CX, CY, .30 * D, a), [x1, y1] = pol(CX, CY, .955 * D, a);
  return `<linearGradient id="ng" gradientUnits="userSpaceOnUse" x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}"><stop offset="0" stop-color="${lv.needle}" stop-opacity=".25"/><stop offset=".35" stop-color="${lv.needle}"/><stop offset="1" stop-color="${lv.needle}"/></linearGradient>`
    + `<mask id="nm" maskUnits="userSpaceOnUse" x="${CX - D}" y="${CY - D}" width="${2 * D}" height="${2 * D}"><path d="${shape(0)}" fill="url(#nf)"/></mask><linearGradient id="nf" gradientUnits="userSpaceOnUse" x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}"><stop offset="0" stop-color="#000"/><stop offset=".40" stop-color="#fff"/></linearGradient><path d="${shape(3.2)}" fill="#000" fill-opacity=".9" filter="url(#soft)"/><path d="${shape(2.2)}" fill="${lv.needle}" fill-opacity=".16" filter="url(#soft)"/><path d="${shape(0)}" fill="url(#ng)"/><path d="${shape(0, .80)}" fill="${lv.core || '#FF9C7E'}" mask="url(#nm)"/>`;
}
// ------------------------------------------------------------------ the nine-cell row (ref_19): 1.82 D wide, cells lean in towards the middle
const RW = 1.86 * D, RY = 1719, RH = 11, EDGE = [0, .0986, .1972, .2958, .3944, .6056, .7042, .8028, .9014, 1];
const CELL = 'ggaaraagg', ON = { g: '#46C765', a: '#E2B768', r: '#FF2F3A' }, DARK = { g: '#0F3B20', a: '#40330F', r: '#3A0A12' }, AT = [4620, 5180, 5810, 6370, 1e9, 6370, 5810, 5180, 4620];
function row(st, lv) {
  let s = ''; const X = (t, dy) => { const o = (t - .5) * RW; return CX + o * (1 - .90 * dy / (RW / 2)); };
  const cell = (i, y0, y1, fill, x = '') => `<path d="M${f(X(EDGE[i], y0) + .9)} ${f(RY + y0)} L${f(X(EDGE[i + 1], y0) - .9)} ${f(RY + y0)} L${f(X(EDGE[i + 1], y1) - .9)} ${f(RY + y1)} L${f(X(EDGE[i], y1) + .9)} ${f(RY + y1)} Z" fill="${fill}" ${x}/>`;
  for (let i = 0; i < 9; i++) {
    const c = CELL[i], on = lv.allRed || st.rpm >= AT[i], col = lv.allRed ? ON.r : on ? ON[c] : DARK[c], o = lv.allRed ? lv.row : 1;
    if (on) s += cell(i, 0, RH, col, `filter="url(#soft4)" fill-opacity="${f(.45 * o)}"`);
    s += cell(i, 0, RH, col, `fill-opacity="${f(o)}"`);
    [[13.5, .20], [23.5, .10], [33, .05]].forEach(([y, m]) => { s += cell(i, y, y + 5.5 - y * .06, col, `fill-opacity="${f(m * o * (on ? 1 : .8))}" mask="url(#off)"`); });
  }
  return s + (lv.strobe !== undefined ? `<rect x="${CX - 15}" y="${RY + 1}" width="30" height="9" rx="1" fill="${lv.strobe ? '#FFFFFF' : '#1A0307'}"/>` : '');
}
// ------------------------------------------------------------------ twin gauges (ref_15): thin circle, 10 to 2 o'clock above, mirrored below
function twin(cx, top, bot, vt, vb, uT, uB, nT, nB) {
  const cy = 1937, r = 76; let s = `<circle cx="${cx}" cy="${cy}" r="${r}" fill="#000" fill-opacity=".72"/><circle cx="${cx}" cy="${cy}" r="${r}" fill="none" stroke="#7A7A7C" stroke-width="1.6"/>`;
  const at = (t) => -60 + 118 * t, ab = (t) => 240 - 118 * t, hi = 88 / 118;
  for (const [an, v] of [[at, vt], [ab, vb]]) {
    const span = (a, b, ...z) => band(cx, cy, z[0] * r, z[1] * r, Math.min(an(a), an(b)), Math.max(an(a), an(b)), z[2], z[3] || '');
    s += span(hi, 1, .845, .965, v >= hi ? '#E0141E' : '#3A0A10');
    for (let k = 0; k < 4; k++) { const rr = (.955 - k * .034) * r, [p, q] = [an(0), an(1)].sort((m, n) => m - n), [p1, q1] = [an(0), an(Math.max(.001, v))].sort((m, n) => m - n); s += arc(cx, cy, rr, p, q, '#3B3536', .8) + arc(cx, cy, rr, p1, q1, '#F1F1F4', 1.3, `stroke-opacity="${[.8, .6, .4, .25][k]}"`); }
    for (const t of [0, 1]) s += ray(cx, cy, .80 * r, .985 * r, an(t), TICK, 2.6); s += ray(cx, cy, .845 * r, .985 * r, an(hi), TICK, 2);
    const a = an(v), [x0, y0] = pol(cx, cy, .37 * r, a), [x1, y1] = pol(cx, cy, .93 * r, a), id = `tn${cx}${an === at ? 'a' : 'b'}`;
    s += `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}"><stop offset="0" stop-color="#FF4A34" stop-opacity="0"/><stop offset=".32" stop-color="#FF4A34" stop-opacity=".12"/><stop offset=".62" stop-color="#FF4A34" stop-opacity=".85"/><stop offset="1" stop-color="#FF4A34"/></linearGradient><line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="#000" stroke-width="6" stroke-opacity=".45"/><line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1 + .01)}" stroke="url(#${id})" stroke-width="3.6"/>`;
  }
  s += `<line x1="${cx - .72 * r}" y1="${cy}" x2="${cx + .72 * r}" y2="${cy}" stroke="#4A4A4C" stroke-width="1.2"/>`;
  const val = (t, u, y) => { const w = String(t).length * 18.5, uw = u === '%' ? 15 : 20, x = cx - (w + uw + 3) / 2; return `<g stroke="#000" stroke-width="4" paint-order="stroke">${T(x, y, 23, t, { a: 'start', w: 600, fill: '#FFFFFF' })}${T(x + w + 3, y, 13, u, { a: 'start', w: 560, fill: '#C8C8C8' })}</g>`; };
  s += val(top, uT, cy - 8) + val(bot, uB, cy + 31);
  return s + TC(cx, cy - 95, 16, nT, { w: 600, ls: .5, fill: TICK }) + TC(cx, cy + 94.5, 16, nB, { w: 600, ls: .5, fill: TICK });
}
// ------------------------------------------------------------------ gear and speed (ref_15: gear upper left, speed upper right)
function figures(st, lv) {
  const two = String(st.gear).length > 1, bw = two ? 165 : 96, bx = 1754 - bw, gx = bx + bw / 2, base = 1816, box = `x="${bx}" y="1719" width="${bw}" height="106" rx="12"`; let s = ''; // two figures: the box keeps its right edge and grows to the left (Lead . Design, 22:19)
  if (lv.gear === 'shift') s += `<rect ${box} fill="#A30A24"/>`;
  if (lv.gear === 'limit') s += `<rect x="${bx + 2.5}" y="1721.5" width="${bw - 5}" height="101" rx="10" fill="none" stroke="#D6D6D6" stroke-width="5"/>`;
  s += T(gx, base, 88, st.gear, { w: 700, fill: '#FFFFFF' });
  return s + T(2285, base, 82, US ? Math.round(st.speed / 1.609344) : st.speed, { a: 'end', w: 600, fill: '#FFFFFF' }) + T(2298, base - 33, 15, US ? 'MPH' : 'km/h', { a: 'start', w: 600, fill: TICK });
}
const LV = {
  idle: { ring: .90, groove: .82, red: .20, needle: '#FF6E4C', gear: '' }, build: { ring: .96, groove: 1, red: .20, needle: '#FF6E4C', gear: '' },
  shift: { ring: 1, over: .9, groove: 1.12, red: 1, needle: '#FFE3DA', core: '#FFE9E2', gear: 'shift', allRed: 1, row: 1 },
  on: { ring: .72, groove: .8, red: .62, needle: '#FFE3DA', core: '#FFE9E2', gear: 'limit', allRed: 1, row: .55, strobe: 1 }, off: { ring: .72, groove: .8, red: .62, needle: '#FFE3DA', core: '#FFE9E2', gear: 'limit', allRed: 1, row: .55, strobe: 0 },
};
export const STATES = {
  '01_idle': [{ rpm: 850, gear: 'N', speed: 0, boost: -.62, power: .06, g: .02, acc: 0, brk: 0, tf: 38, tr: 36 }, LV.idle],
  '02_mid_cruise': [{ rpm: 4300, gear: 4, speed: 118, boost: .28, power: 1.5, g: .22, acc: .42, brk: 0, tf: 74, tr: 71 }, LV.idle],
  '03_build_up': [{ rpm: 6450, gear: 4, speed: 178, boost: 1.12, power: 3.0, g: .34, acc: 1, brk: 0, tf: 82, tr: 85 }, LV.build],
  '04_shift_held': [{ rpm: 7000, gear: 4, speed: 193, boost: 1.18, power: 3.13, g: .32, acc: 1, brk: 0, tf: 83, tr: 87 }, LV.shift],
  '05_limiter_on': [{ rpm: 8000, gear: 4, speed: 221, boost: 1.02, power: 2.8, g: .12, acc: 1, brk: 0, tf: 84, tr: 89 }, LV.on],
  '06_limiter_off': [{ rpm: 8000, gear: 4, speed: 221, boost: 1.02, power: 2.8, g: .12, acc: 1, brk: 0, tf: 84, tr: 89 }, LV.off],
  '07_drift_braking': [{ rpm: 5400, gear: 3, speed: 96, boost: -.35, power: .4, g: 1.18, acc: .2, brk: .7, tf: 97, tr: 104 }, LV.build],
  '08_strong_car_gear_10': [{ rpm: 5200, gear: 10, speed: 344, boost: 2.05, power: 8.2, g: .46, acc: 1, brk: 0, tf: 88, tr: 93, big: 1 }, LV.build],
  '09_gear_10_limiter': [{ rpm: 8000, gear: 10, speed: 402, boost: 1.9, power: 7.6, g: .15, acc: 1, brk: 0, tf: 90, tr: 96, big: 1 }, LV.on],
};
const HW = b64(opt.hw || `${HERE}/hw_${FACE}.png`), RING = b64(`${HERE}/ring.png`), FLARE = b64(`${HERE}/flare.png`), GLASS = b64(`${HERE}/glass.png`), SPILL = b64(opt.spill || `${HERE}/spill_${opt.lamp === 'blue' ? 'white' : opt.lamp || 'pink'}.png`), LOGO = b64(LF);
const DEFS = `<defs><clipPath id="pane"><path d="M1582 1709 H2258 L2390 1760 V2034 L2324 2053 L2128 2051 H1712 L1516 2053 L1450 2034 V1760 Z"/></clipPath><filter id="soft" x="-1" y="-1" width="3" height="3"><feGaussianBlur stdDeviation="2.2"/></filter><filter id="soft4" x="-1" y="-1.5" width="3" height="4"><feGaussianBlur stdDeviation="4"/></filter><filter id="ends" x="-.1" y="-.1" width="1.2" height="1.2"><feGaussianBlur stdDeviation="4.5"/></filter><filter id="hot" x="-.2" y="-.2" width="1.4" height="1.4"><feGaussianBlur stdDeviation="2.4"/></filter>
<filter id="toWhite"><feColorMatrix type="matrix" values=".62 .3 .3 0 0 .62 .3 .3 0 0 .68 .3 .3 0 0 0 0 0 1 0"/></filter><filter id="toBlue"><feColorMatrix type="matrix" values=".05 .75 0 0 0 .22 .75 0 0 0 .74 .35 0 0 0 0 0 0 1 0"/></filter><filter id="toAmber"><feColorMatrix type="matrix" values="1 0 0 0 0 .30 .18 0 0 0 .02 0 0 0 0 0 0 0 1 0"/></filter>
<filter id="rim" x="-.15" y="-.8" width="1.3" height="2.6" color-interpolation-filters="sRGB"><feMorphology in="SourceAlpha" operator="dilate" radius="2.2"/><feGaussianBlur stdDeviation=".7"/><feComponentTransfer><feFuncA type="linear" slope="1.6"/></feComponentTransfer></filter><filter id="fat" x="-.05" y="-.3" width="1.1" height="1.6"><feMorphology operator="dilate" radius=".55"/></filter><filter id="dim"><feComponentTransfer><feFuncR type="linear" slope=".62"/><feFuncG type="linear" slope=".62"/><feFuncB type="linear" slope=".62"/></feComponentTransfer></filter><filter id="fall" x="-.15" y="-1.5" width="1.3" height="4" color-interpolation-filters="sRGB"><feGaussianBlur in="SourceAlpha" stdDeviation="4"/></filter><linearGradient id="chrome2" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#D2D2D8"/><stop offset=".42" stop-color="#A6A6AE"/><stop offset=".5" stop-color="#7C7C84"/><stop offset=".62" stop-color="#94949C"/><stop offset="1" stop-color="#C6C6CC"/></linearGradient>
<linearGradient id="chrome" x1="0" y1="0" x2="0" y2="1"><stop offset=".26" stop-color="#96969C"/><stop offset=".45" stop-color="#6E6E74"/><stop offset=".50" stop-color="#232326"/><stop offset=".62" stop-color="#45454A"/><stop offset=".80" stop-color="#7E7E84"/></linearGradient>
<mask id="off" maskUnits="userSpaceOnUse" x="1700" y="1690" width="440" height="120"><rect x="1700" y="1690" width="440" height="120" fill="#fff"/><circle cx="${CX}" cy="${CY}" r="${1.06 * D}" fill="#000"/></mask></defs>`;
const css = `@font-face{font-family:NS;src:url("file:///${encodeURI(REPO)}/assets/fonts/noto-sans/NotoSans%5Bwdth,wght%5D.ttf");font-weight:100 900;font-stretch:62.5% 100%}@font-face{font-family:MIC;src:url("file:///${encodeURI(REPO)}/assets/fonts/michroma/Michroma-Regular.ttf")}html,body{margin:0;background:#000}`;
for (const [name, [st, lv]] of Object.entries(STATES)) {
  const s = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${DEFS}<rect width="3840" height="2160" fill="#000"/>`
    + `<image href="${HW}" x="1200" y="1505" width="1440" height="570"/><image href="${SPILL}" x="1200" y="1505" width="1440" height="570" opacity="${f(Math.min(1, .62 + .38 * lv.ring * (lv.over ? 1 : .6)))}"/><g id="screen" clip-path="url(#pane)">${row(st, lv)}${dial(st, lv)}${nameplate()}${needle(st, lv)}${emblem()}${twin(1603, Math.round(st.acc * 100), Math.round(st.brk * 100), st.acc, st.brk, '%', '%', 'ACCEL', 'BRAKE')}${twin(2237, st.tf, st.tr, (st.tf - 20) / 110, (st.tr - 20) / 110, '°C', '°C', 'TYRE F', 'TYRE R')}${figures(st, lv)}${opt.glass === 'none' ? '' : `<image href="${GLASS}" x="1200" y="1505" width="1440" height="570"/>`}</g>`
    + `<g id="pods">${pod(0, st)}${pod(1, st)}${pod(2, st)}</g></svg>`;
  writeFileSync(`${OUT}/${name}.svg`, s); writeFileSync(`${OUT}/${name}.html`, `<!doctype html><html><head><meta charset="utf-8"><style>${css}</style></head><body>${s}</body></html>`);
}
if (opt.zones) { // the cruise board in single layers for Penpot (vector parts only; pictures are uploaded on their own)
  mkdirSync(`${OUT}/zones`, { recursive: true }); const [st, lv] = STATES['02_mid_cruise'], noImg = (q) => q.replace(/<image [^>]*\/>/g, '');
  const Z = { row: row(st, lv), dial: dial(st, lv), needle: needle(st, lv), throttle_brake: twin(1603, 42, 0, .42, 0, '%', '%', 'ACCEL', 'BRAKE'), tyres: twin(2237, 74, 71, 54 / 110, 51 / 110, '°C', '°C', 'TYRE F', 'TYRE R'), gear_speed: figures(st, lv), pod_boost: pod(0, st), pod_power: pod(1, st), pod_g: pod(2, st) };
  const page = (k, body) => writeFileSync(`${OUT}/${k}.html`, `<!doctype html><html><head><meta charset="utf-8"><style>${css.replace('background:#000', 'background:transparent')}</style></head><body><svg xmlns="http://www.w3.org/2000/svg" width="1480" height="600" viewBox="1180 1495 1480 600">${DEFS}${body}</svg></body></html>`);
  const print = (i) => pod(i, st).replace(/<path d="[^"]*" f[^>]*filter="url\(#soft\)"[\s\S]*$/, '');
  page('plate_with_print', `<image href="${HW}" x="1200" y="1505" width="1440" height="570"/>${print(0)}${print(1)}${print(2)}`); page('name_print', nameplate()); page('emblem_chrome', emblem());
  for (const [k, v] of Object.entries(Z)) writeFileSync(`${OUT}/zones/${k}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="1480" height="600" viewBox="1180 1495 1480 600">${DEFS}${noImg(v)}</svg>`);
}
console.log('ok');
