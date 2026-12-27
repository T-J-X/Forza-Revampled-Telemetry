// RetroCyber rework board R2.1 generator (scratch tool, not a repo file). R2 (R0 PASS 2026-12-16)
// with: the real logo dials left-aligned in a zone they read in at 1:1, the legend lower to make
// room, the slants' scale figures centred over their own slant, print at 0.195 and a dimmer lens reflection (4.5:1 for print under its peak), even cells
// (a real tube's cells are evenly lit to a crisp edge), lens bounds as the code's.
// Toyota Supra A70 Panoramic Digital Meter, reworked against issue #102.
// Usage: node rc_board_r1.mjs <outdir>   -> one 3840x2160 HTML per state, dash at its true 4K anchor.
import { writeFileSync, mkdirSync } from 'node:fs';
const OUT = process.argv[2];
mkdirSync(OUT, { recursive: true });
const FONT = 'file:///C:/Users/Terry/Documents/FOV%20and%20Dash%20digtal%20clusters/assets/fonts/titillium-web/';
const f2 = (n) => (+n).toFixed(2);

// ---- levels (relative luminance in comments) ----
const PRINT = '#7A7A7A';        // static print 0.195 (F2: >= 0.175, under the 0.20 cap)
const LOGOS = 'file:///C:/Users/Terry/Documents/FOV%20and%20Dash%20digtal%20clusters/assets/logos/';
const DIALS = { toyota: [1024, 758], porsche: [1024, 128], bmw: [1024, 1024], ferrari: [1024, 276] };
const SCALE = '#64802A';        // static yellow-green scale arc ~0.185
const RED_STATIC = '#A82616';   // static red-zone arc ~0.09
const MOULD = ['#3A3A3F', '#1C1C20', '#0E0E10']; // graphite moulding (static, <= 0.05)
const PALETTES = {
  a70:   { name: 'A70 (default)', bar: '#8CB838', barCore: '#B4E05A', driven: '#CBFF63', dig: '#3CE8B4', digCore: '#9AF8DA', gear: '#FFB84A', gearCore: '#FFD890' },
  bluegreen: { name: 'Blue-green tube', bar: '#2EC89A', barCore: '#6AF0C4', driven: '#8CFFDC', dig: '#3CE8B4', digCore: '#9AF8DA', gear: '#FFB84A', gearCore: '#FFD890' },
  amber: { name: 'Amber filter', bar: '#E89A2E', barCore: '#FFC060', driven: '#FFD28C', dig: '#FFB040', digCore: '#FFD890', gear: '#7CE8FF', gearCore: '#C8F6FF' },
  ice:   { name: 'Ice-blue filter', bar: '#5AB8F0', barCore: '#9AD8FF', driven: '#B4E4FF', dig: '#7CD8FF', digCore: '#C8F0FF', gear: '#FFB84A', gearCore: '#FFD890' },
};
const TIP = '#E8FFF4';
const CUE_HOT = '#FFD8C8', CUE_GLOW = '#FF4A2A', CUE_DIM = '#C83020';

// ---- geometry, local px round the anchor ----
const VIEWS = {
  cockpit: {
    anchor: [1920, 1835], lens: [-698, -298, 698, 210], r: 36, strip: -172, hump: [-550, 340], ring: 22,
    tach: { x0: -470, x1: 300, yl: -138, yr: -150, sag: 30, band: 54, gap: 12, num: 26, cueUp: 12, cueDn: 8 },
    label: { x: -470, y: -222, cap: 18 }, logo: [-470, -288, -70, -244],
    pedal: [-676, -140, -556, 140], slip: [352, -140, 420, 140], gauges: [446, -140, 676, 140],
    speed: { x: -230, y: 116, cap: 128 }, gear: { x: 160, y: 116, cap: 190 },
    gread: { x: -470, y: 116, cap: 62 }, rule: 150, labelY: 186, labelCap: 18, figCap: 18,
  },
  hood: {
    anchor: [1920, 1760], lens: [-862, -202, 862, 150], r: 30, strip: -140, hump: [-722, 442], ring: 18,
    tach: { x0: -640, x1: 400, yl: -82, yr: -92, sag: 22, band: 40, gap: 10, num: 22, cueUp: 10, cueDn: 6 },
    label: { x: -640, y: -165, cap: 15 }, logo: [-440, -190, -130, -154],
    pedal: [-850, -116, -740, 92], slip: [462, -116, 524, 92], gauges: [546, -116, 840, 92],
    speed: { x: -380, y: 72, cap: 96 }, gear: { x: 240, y: 90, cap: 118 },
    gread: { x: -640, y: 72, cap: 54 }, rule: 100, labelY: 132, labelCap: 16, figCap: 18,
  },
};

// ---- seven-segment digits (one segment set for speed, gear and G: F5, F14) ----
const SEG = { '0': 'abcdef', '1': 'bc', '2': 'abdeg', '3': 'abcdg', '4': 'bcfg', '5': 'acdfg', '6': 'acdefg', '7': 'abc', '8': 'abcdefg', '9': 'abcdfg', 'N': 'abcef', 'R': 'eg', '-': 'g', ' ': '' };
function digit(x, y, cap, ch, col, core, ghost = true, point = false, halo = 0.55) {
  // x,y = bottom-left of the digit cell; slanted 9 degrees like the A70's speed.
  const h = cap, w = cap * 0.54, t = cap * 0.13, g = t * 0.18, L = t / 2, Rr = w - t / 2, T = t / 2, M = h / 2, B = h - t / 2;
  const hs = (x0, x1, yy) => `${x0},${yy} ${x0 + t / 2},${yy - t / 2} ${x1 - t / 2},${yy - t / 2} ${x1},${yy} ${x1 - t / 2},${yy + t / 2} ${x0 + t / 2},${yy + t / 2}`;
  const vs = (xx, y0, y1) => `${xx},${y0} ${xx + t / 2},${y0 + t / 2} ${xx + t / 2},${y1 - t / 2} ${xx},${y1} ${xx - t / 2},${y1 - t / 2} ${xx - t / 2},${y0 + t / 2}`;
  const P = { a: hs(L + g, Rr - g, T), g: hs(L + g, Rr - g, M), d: hs(L + g, Rr - g, B), f: vs(L, T + g, M - g), b: vs(Rr, T + g, M - g), e: vs(L, M + g, B - g), c: vs(Rr, M + g, B - g) };
  const on = SEG[ch] || '';
  let ghostS = '', lit = '';
  for (const k of 'abcdefg') {
    if (on.includes(k)) lit += `<polygon points="${P[k]}"/>`;
    else if (ghost) ghostS += `<polygon points="${P[k]}"/>`;
  }
  const pt = `<rect x="${w + t * 0.35}" y="${h - t}" width="${t}" height="${t}"/>`;
  let s = `<g transform="translate(${f2(x)} ${f2(y - h)}) skewX(-9)">`;
  if (ghostS) s += `<g fill="${col}" fill-opacity="0.07">${ghostS}${point ? '' : ''}</g>`;
  if (lit || point) s += litGroup(`${lit}${point ? pt : ''}`, col, core, cap * 0.05, 1, halo);
  return s + `</g>`;
}
// lit phosphor: glow, body, hot core, mesh only over lit phosphor
function litGroup(shapes, col, core, glowR = 5, op = 1, halo = 0.55, body = null) {
  const mix = (i) => Math.round(parseInt(col.slice(i, i + 2), 16) * 0.25 + parseInt(core.slice(i, i + 2), 16) * 0.75);
  const seen = body || `rgb(${mix(1)},${mix(3)},${mix(5)})`;
  return `<g opacity="${op}"><g fill="${col}" filter="url(#glow${Math.min(3, Math.max(1, Math.round(glowR / 4)))})" opacity="${halo}">${shapes}</g>` +
    `<g fill="${seen}">${shapes}</g><g fill="url(#mesh)">${shapes}</g></g>`;
}
function number(x, y, cap, str, col, core, cells, ghost = true) {
  const pitch = cap * 0.54 + cap * 0.22;
  let s = '';
  const padded = str.padStart(cells, ' ');
  for (let i = 0; i < cells; i++) {
    const ch = padded[i];
    s += digit(x + i * pitch, y, cap, ch === '.' ? ' ' : ch, col, core, ghost);
  }
  return s;
}
const txt = (x, y, size, str, o = {}) => `<text x="${f2(x)}" y="${f2(y)}" font-family="TW" font-weight="${o.w || 600}" font-size="${size / 0.69}" fill="${o.fill || PRINT}" text-anchor="${o.anchor || 'start'}" letter-spacing="${o.ls || 0.5}">${str}</text>`;

// ---- pictograms (F12): A70 line style, print level ----
function icon(kind, x, y, s) {
  const st = `fill="none" stroke="${PRINT}" stroke-width="${f2(s * 0.09)}" stroke-linecap="round" stroke-linejoin="round"`;
  const k = s / 20; const T = (d) => `<path transform="translate(${f2(x)} ${f2(y)}) scale(${f2(k)})" d="${d}" ${st.replace(/stroke-width="[^"]+"/, `stroke-width="${f2(1.8)}"`)}/>`;
  switch (kind) {
    case 'thr': return T('M5,2 L15,2 L17,18 L3,18 Z M7,6 L13,6 M7,10 L13,10 M7,14 L13,14');           // accelerator pedal, ribbed
    case 'brk': return T('M10,4 A6,6 0 1 1 9.99,4 M3.5,4.5 A9,9 0 0 0 3.5,15.5 M16.5,4.5 A9,9 0 0 1 16.5,15.5 M10,7 L10,11 M10,13.2 L10,13.4'); // brake telltale
    case 'slip': return T('M3,11 L5,6 L15,6 L17,11 L17,14 L3,14 Z M5,14 L5,16 M15,14 L15,16 M2,18 Q5,16 8,18 Q11,20 14,18 Q17,16 19,18'); // car + skid
    case 'pwr': return T('M3,8 L6,8 L6,5 L13,5 L15,8 L18,8 L18,15 L14,15 L12,17 L6,17 L6,14 L3,14 Z M1,10 L3,10 M1,12 L3,12'); // engine
    case 'boost': return T('M10,4 A6,6 0 1 1 9.99,4 M10,7 A3,3 0 1 1 9.99,7 M16,10 L19,10 L19,4 M4,16 L2,19 L7,19'); // turbo snail
  }
  return '';
}

// ---- tach (W1, W2) ----
function tachPath(v) {
  const t = v.tach, X = (u) => t.x0 + (t.x1 - t.x0) * u, Y = (u) => t.yl + (t.yr - t.yl) * u - t.sag * 4 * u * (1 - u);
  return { X, Y };
}
// the shift state: from the shift point, and on the limiter
const shifted = (st) => st.limiter || st.rpm >= st.shift;
function tach(v, st, pal) {
  const t = v.tach, { X, Y } = tachPath(v);
  const max = st.max, n = max * 4, redFrom = st.redFrom; // one bar per 250 rpm
  let s = '';
  // scale arc, ticks, numerals (white print), red zone arc
  let arcG = '', arcR = '';
  const steps = 360;
  for (let i = 0; i < steps; i++) {
    const u0 = i / steps, u1 = (i + 1) / steps, r0 = u0 * max, seg = `M${f2(X(u0))},${f2(Y(u0))} L${f2(X(u1))},${f2(Y(u1))}`;
    if (r0 >= redFrom - 1e-6) arcR += seg + ' '; else arcG += seg + ' ';
  }
  s += `<path d="${arcG}" stroke="${SCALE}" stroke-width="3" fill="none"/>`;
  s += `<path d="${arcR}" stroke="${RED_STATIC}" stroke-width="3" fill="none"/>`;
  for (let k = 0; k <= max * 2; k++) {
    const u = k / (max * 2), major = k % 2 === 0, red = k / 2 >= redFrom;
    s += `<line x1="${f2(X(u))}" y1="${f2(Y(u) - (major ? 6 : 3))}" x2="${f2(X(u))}" y2="${f2(Y(u) + (major ? 12 : 7))}" stroke="${red ? RED_STATIC : SCALE}" stroke-width="${major ? 3 : 2}"/>`;
    if (major) s += txt(X(u), Y(u) - t.cueUp - 7, t.num, String(k / 2), { anchor: 'middle', w: 600, ls: 0 });
  }
  for (const r of [redFrom, st.limit || max]) {
    const u = r / max;
    s += `<line x1="${f2(X(u))}" y1="${f2(Y(u))}" x2="${f2(X(u))}" y2="${f2(Y(u) + 12)}" stroke="${RED_STATIC}" stroke-width="3"/>`;
  }
  // baseline: plain curve, constant distance under the arc
  let base = '';
  for (let i = 0; i <= steps; i++) { const u = i / steps; base += `${i ? 'L' : 'M'}${f2(X(u))},${f2(Y(u) + t.gap + t.band + 6)} `; }
  s += `<path d="${base}" stroke="${SCALE}" stroke-width="2.5" fill="none"/>`;
  // bars: constant height inside the band, whole bars switch, next bar dimmed by duty
  const pitch = (t.x1 - t.x0) / n, bw = pitch * 0.62;
  const idleBars = Math.floor(st.idle / 250), litBars = st.rpm / 250;
  let ghost = '', lit = '', duty = '';
  for (let i = 0; i < n; i++) {
    const u = (i + 0.5) / n, x = X(u) - bw / 2, y = Y(u) + t.gap;
    const r = `<rect x="${f2(x)}" y="${f2(y)}" width="${f2(bw)}" height="${t.band}"/>`;
    if (i < idleBars) ghost += r;                       // F24: below idle stays at ghost level
    else if (i + 1 <= litBars) lit += r;
    else if (i < litBars) duty += r; else ghost += r;
  }
  s += `<g fill="${pal.bar}" fill-opacity="0.07">${ghost}</g>`;
  const barOp = st.limiter ? 0.6 : 1;                    // F1: at the limiter the band steps back
  const hot = shifted(st) && !st.limiter;                // the band steps up from the shift point
  if (lit) s += litGroup(lit, pal.bar, pal.barCore, 6, barOp, hot ? 1 : 0.55, hot ? pal.driven : null);
  if (duty) s += litGroup(duty, pal.bar, pal.barCore, 6, barOp * 0.45);
  // shift and limiter cue: the red-zone arc itself thickens and lights (rev-limiter law)
  const limit = st.limit || max, segs = Math.ceil((limit - redFrom) * 4 - 1e-6);
  let cueOn = '', cueGap = '', cueTip = '';
  for (let j = 0; j < segs; j++) {
    const r0 = redFrom + j * 0.25, r1 = Math.min(limit, r0 + 0.25), u0 = r0 / max + 0.002, u1 = r1 / max - 0.004;
    let d = '';
    const k = 8;
    for (let q = 0; q <= k; q++) { const u = u0 + (u1 - u0) * q / k; d += `${q ? 'L' : 'M'}${f2(X(u))},${f2(Y(u) - t.cueUp)} `; }
    for (let q = k; q >= 0; q--) { const u = u0 + (u1 - u0) * q / k; d += `L${f2(X(u))},${f2(Y(u) + t.cueDn)} `; }
    const p = `<path d="${d}Z"/>`;
    const litSeg = st.limiter ? true : st.rpm / 1000 >= r0 - 1e-6 && st.rpm >= st.shift;
    if (st.limiter && j === segs - 1) cueTip += p;           // R0: only the last segment strobes
    else if (st.limiter && segs >= 3 && j === segs - 2) cueGap += p;      // one dim segment between steady and strobe
    else if (litSeg) cueOn += p;
  }
  if (cueOn) {
    s += `<g><g fill="${CUE_GLOW}" filter="url(#glow3)" opacity="0.95">${cueOn}</g><g fill="${CUE_GLOW}" filter="url(#glow1)" opacity="0.9">${cueOn}</g><g fill="${CUE_GLOW}">${cueOn}</g><g fill="${CUE_HOT}" filter="url(#core)" opacity="0.9">${cueOn}</g></g>`;
  }
  if (cueGap) s += `<g fill="${CUE_DIM}" opacity="0.85">${cueGap}</g>`;
  if (cueTip) {
    if (st.phase === 'off') s += `<g fill="${CUE_DIM}" opacity="0.85">${cueTip}</g>`; // dim-lit, never dark (F28)
    else s += `<g><g fill="${TIP}" filter="url(#glow1)" opacity="0.7">${cueTip}</g><g fill="${TIP}">${cueTip}</g></g>`; // unfiltered phosphor white
  }
  return s;
}

// ---- side gauges (W4, W7) ----
function column(x0, y0, x1, y1, frac, pal, label, ic, scaleTop, scaleBot, cap) {
  const n = 10, gap = 7, h = (y1 - y0 - (n - 1) * gap) / n, w = Math.min(36, (x1 - x0) * 0.55);
  let s = '', ghost = '', lit = '';
  const bx = x0 + 4;
  for (let i = 0; i < n; i++) {
    const y = y1 - (i + 1) * h - i * gap, r = `<rect x="${f2(bx)}" y="${f2(y)}" width="${f2(w)}" height="${f2(h)}"/>`;
    if (i < Math.round(frac * n)) lit += r; else ghost += r;
  }
  s += `<g fill="${pal.bar}" fill-opacity="0.07">${ghost}</g>`;
  if (lit) s += litGroup(lit, pal.bar, pal.barCore, 5);
  // A70 bracket: open frame on the right with end ticks
  const fx = bx + w + 8;
  s += `<path d="M${f2(fx - 8)},${f2(y0 - 4)} L${f2(fx)},${f2(y0 - 4)} L${f2(fx)},${f2(y1 + 4)} L${f2(fx - 8)},${f2(y1 + 4)} M${f2(fx)},${f2((y0 + y1) / 2)} L${f2(fx - 6)},${f2((y0 + y1) / 2)}" stroke="${PRINT}" stroke-width="2.5" fill="none"/>`;
  if (scaleTop) s += txt(fx + 6, y0 + cap * 0.7, cap, scaleTop, { w: 600, ls: 0 });
  if (scaleBot) s += txt(fx + 6, y1, cap, scaleBot, { w: 600, ls: 0 });
  return s;
}
function slant(x0, y0, x1, y1, frac, pal, zeroAt) {
  // A70 slanted outline gauge: parallelogram frame, horizontal segments fill from the bottom
  const n = 11, gap = 6, h = (y1 - y0 - (n - 1) * gap) / n, w = x1 - x0, lean = (y1 - y0) * 0.2, sw = w - lean;
  let s = '', ghost = '', lit = '';
  for (let i = 0; i < n; i++) {
    const yb = y1 - i * (h + gap), yt = yb - h, sx = (yy) => x0 + lean * (y1 - yy) / (y1 - y0);
    const p = `<polygon points="${f2(sx(yb) + 6)},${f2(yb)} ${f2(sx(yb) + sw - 6)},${f2(yb)} ${f2(sx(yt) + sw - 6)},${f2(yt)} ${f2(sx(yt) + 6)},${f2(yt)}"/>`;
    if (i < Math.round(frac * n)) lit += p; else ghost += p;
  }
  s += `<g fill="${pal.bar}" fill-opacity="0.07">${ghost}</g>`;
  if (lit) s += litGroup(lit, pal.bar, pal.barCore, 5);
  const fr = `M${f2(x0)},${f2(y1 + 4)} L${f2(x0 + lean)},${f2(y0 - 4)} M${f2(x0 + sw)},${f2(y1 + 4)} L${f2(x0 + w)},${f2(y0 - 4)}`;
  s += `<path d="${fr}" stroke="${PRINT}" stroke-width="2.5" fill="none"/>`;
  if (zeroAt != null) { // F8: the boost zero tick on the boost slant's own right edge
    const yy = y1 - zeroAt * (y1 - y0), xx = x0 + sw + lean * (y1 - yy) / (y1 - y0);
    s += `<line x1="${f2(xx - 2)}" y1="${f2(yy)}" x2="${f2(xx + 8)}" y2="${f2(yy)}" stroke="${PRINT}" stroke-width="2.5"/>` + txt(xx + 11, yy + 6, 18, '0', { ls: 0 });
  }
  return s;
}

// ---- lens, surround, reflection (W8, W9) ----
function lensPath(v, inset = 0) {
  const [x0, y0, x1, y1] = v.lens, r = v.r, [h0, h1] = v.hump, st = v.strip;
  const a = x0 + inset, b = x1 - inset, top = y0 + inset, bot = y1 - inset, sy = st + inset, hl = h0 + inset, hr = h1 - inset, rr = Math.max(4, r - inset), k = Math.max(0.2, Math.min(1.2, (sy - top - rr) / rr));
  return `M${a + rr},${bot} L${b - rr},${bot} Q${b},${bot} ${b},${bot - rr} L${b},${sy + rr} Q${b},${sy} ${b - rr},${sy} ` +
    `L${hr + rr * 1.6},${sy} C${hr + rr * 0.6},${sy} ${hr},${sy - rr * 0.2} ${hr},${sy - rr * k} L${hr},${top + rr} Q${hr},${top} ${hr - rr},${top} ` +
    `L${hl + rr},${top} Q${hl},${top} ${hl},${top + rr} L${hl},${sy - rr * k} C${hl},${sy - rr * 0.2} ${hl - rr * 0.6},${sy} ${hl - rr * 1.6},${sy} ` +
    `L${a + rr},${sy} Q${a},${sy} ${a},${sy + rr} L${a},${bot - rr} Q${a},${bot} ${a + rr},${bot} Z`;
}
function housing(v) {
  const ring = v.ring;
  let s = `<path d="${lensPath(v, -ring)}" fill="url(#mould)"/>`;
  s += `<path d="${lensPath(v, -ring + 3)}" fill="none" stroke="#4A4A50" stroke-width="1.6"/>`;     // polished chamfer edge
  s += `<path d="${lensPath(v, -6)}" fill="none" stroke="#2A2A2F" stroke-width="6"/>`;             // stepped shoulder
  s += `<path d="${lensPath(v, 0)}" fill="#000"/>`;
  s += `<path d="${lensPath(v, 0)}" fill="none" stroke="#050506" stroke-width="2"/>`;              // dark contact line
  return s;
}
function lensFx(v) {
  // smoked PMMA: one soft studio reflection band across the upper third, rim catches light (F18, F19)
  const [x0, y0, x1, y1] = v.lens;
  let s = `<g clip-path="url(#lensclip)">`;
  s += `<rect x="${x0}" y="${y0}" width="${x1 - x0}" height="${(y1 - y0) * 0.42}" fill="url(#refl)"/>`;
  s += `<path d="${lensPath(v, 2)}" fill="none" stroke="url(#rim)" stroke-width="3"/>`;
  return s + `</g>`;
}

function logo(v, brand = 'toyota') {
  if (!v.logo) return '';
  const [x0, y0, x1, y1] = v.logo, pad = Math.min(x1 - x0, y1 - y0) * 0.12;
  // The driver's own name in place of a brand: left-aligned, the kit's wordmark style.
  if (brand === 'name') return txt(x0, (y0 + y1) / 2 + (y1 - y0) * 0.25, (y1 - y0) * 0.5, 'TJX', { w: 700, ls: 4 });
  // The kit's fit (aspect kept, 12 % padding), then moved to the legend's left edge.
  const [iw, ih] = DIALS[brand], k = Math.min((x1 - x0 - 2 * pad) / iw, (y1 - y0 - 2 * pad) / ih);
  const w = iw * k, h = ih * k, cy = (y0 + y1) / 2 - (y1 - y0) * 0.02;
  return `<image href="${LOGOS}${brand}_dial.png" x="${f2(x0)}" y="${f2(cy - h / 2)}" width="${f2(w)}" height="${f2(h)}" filter="url(#print)"/>`;
}

function dash(view, st, pal) {
  const v = VIEWS[view];
  let s = `<g transform="translate(${v.anchor[0]} ${v.anchor[1]})">`;
  s += housing(v);
  s += logo(v, st.brand);
  s += txt(v.label.x, v.label.y, v.label.cap, 'TACH ×1000r/min', { w: 600 });
  s += tach(v, st, pal);
  // G readout (TWIN TRIP's place): filled segments at the side gauges' level; "0." held at print level (F24)
  const g = v.gread, gp = g.cap * 0.76, gi = Math.floor(st.g), gt = Math.round((st.g - gi) * 10);
  s += digit(g.x, g.y, g.cap, String(gi), gi === 0 ? PRINT : pal.dig, gi === 0 ? PRINT : pal.digCore, true, true);
  s += digit(g.x + g.cap * 0.82, g.y, g.cap, String(gt), pal.dig, pal.digCore);
  s += txt(g.x + g.cap * 1.5, g.y, v.labelCap, 'G', {});
  // speed, ghost 888
  const sp = v.speed;
  s += number(sp.x, sp.y, sp.cap, String(st.speed), pal.dig, pal.digCore, 3);
  s += txt(sp.x + 3 * (sp.cap * 0.76) + 4, sp.y, v.labelCap, 'MPH', {});
  // gear: amber tube, same segment set as the speed; two cells from 10 (F6)
  const gr = v.gear;
  if (String(st.gear).length > 1) s += number(gr.x - gr.cap * 0.3, gr.y, gr.cap * 0.8, String(st.gear), pal.gear, pal.gearCore, 2);
  else s += digit(gr.x, gr.y, gr.cap, String(st.gear), pal.gear, pal.gearCore, true, false, shifted(st) ? 1 : 0.55);
  // side windows
  const [px0, py0, px1, py1] = v.pedal, pw = (px1 - px0) / 2;
  s += column(px0, py0 + 32, px0 + pw, py1, st.thr, pal, 'THR', 'thr', null, null, 16);
  s += column(px0 + pw, py0 + 32, px1, py1, st.brk, pal, 'BRK', 'brk', null, null, 16);
  const [sx0, sy0, sx1, sy1] = v.slip;
  s += column(sx0, sy0, sx1, sy1, st.slip / 45, pal, 'SLIP', 'slip', '45°', '0', 16);
  const [gx0, gy0, gx1, gy1] = v.gauges, gw = (gx1 - gx0) / 2;
  s += slant(gx0 + 6, gy0 + 26, gx0 + gw - 6, gy1, st.pwr, pal, null);
  s += slant(gx0 + gw + 6, gy0 + 26, gx1 - 22, gy1, st.boost, pal, 0.3);
  // The scale figures stand centred over the top of their own slant.
  const lean = (gy1 - gy0 - 26) * 0.2, over = (a, b) => (a + lean + b) / 2;
  s += txt(over(gx0 + 6, gx0 + gw - 6), gy0 + 14, v.figCap, `${st.hpScale} HP`, { anchor: 'middle', ls: 0 });
  s += txt(over(gx0 + gw + 6, gx1 - 22), gy0 + 14, v.figCap, '20 psi', { anchor: 'middle', ls: 0 });
  // the A70's white rule with its step, labels and pictograms under it
  const [lx0, , lx1] = v.lens, ry = v.rule, step = v.slip[0] - 16;
  s += `<path d="M${lx0 + 24},${ry} L${step - 14},${ry} L${step},${ry - 10} L${lx1 - 24},${ry - 10}" stroke="${PRINT}" stroke-width="2" fill="none"/>`;
  const ly = v.labelY, ic = v.labelCap * 1.25, L = (x, str, icn, dy = 0) => (icn ? icon(icn, x - ic - 6, ly - ic * 0.85 + dy, ic) : '') + txt(x, ly + dy, v.labelCap, str, {});
  s += L(px0 + 4, 'THR', null) + L(px0 + pw + 4, 'BRK', null) + icon('thr', px0 + 8, py0, 22) + icon('brk', px0 + pw + 8, py0, 22);
  s += L(g.x + 12, 'G-LOAD', null) + L(sp.x + 70, 'SPEED', null) + L(gr.x + 6, 'GEAR', null);
  s += L(sx0 + 26, 'SLIP', 'slip', -10) + L(gx0 + 36, 'POWER', 'pwr', -10) + L(gx0 + gw + 44, 'BOOST', 'boost', -10);
  s += lensFx(v);
  return s + `</g>`;
}

function defs(view) {
  const v = VIEWS[view];
  return `<defs>
<pattern id="mesh" width="5" height="4.33" patternUnits="userSpaceOnUse"><circle cx="1.25" cy="1.08" r="0.62" fill="#000" fill-opacity="0.35"/><circle cx="3.75" cy="3.25" r="0.62" fill="#000" fill-opacity="0.35"/></pattern>
<filter id="glow1" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="4"/></filter>
<filter id="glow2" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="7"/></filter>
<filter id="glow3" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="10"/></filter>
<filter id="print" color-interpolation-filters="sRGB"><feColorMatrix type="matrix" values="0.478 0 0 0 0 0 0.478 0 0 0 0 0 0.478 0 0 0 0 0 1 0"/></filter>
<filter id="core" x="-20%" y="-20%" width="140%" height="140%"><feMorphology operator="erode" radius="1.6"/><feGaussianBlur stdDeviation="0.8"/></filter>
<linearGradient id="mould" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${MOULD[0]}"/><stop offset="0.35" stop-color="${MOULD[1]}"/><stop offset="1" stop-color="${MOULD[2]}"/></linearGradient>
<linearGradient id="refl" x1="0" y1="0" x2="0.6" y2="1"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset="0.45" stop-color="#C8D4DC" stop-opacity="0.073"/><stop offset="0.62" stop-color="#C8D4DC" stop-opacity="0.014"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
<linearGradient id="rim" x1="0" y1="0" x2="1" y2="0.3"><stop offset="0" stop-color="#7A8890" stop-opacity="0.55"/><stop offset="0.3" stop-color="#2A3034" stop-opacity="0.4"/><stop offset="0.7" stop-color="#20262A" stop-opacity="0.3"/><stop offset="1" stop-color="#6A7880" stop-opacity="0.5"/></linearGradient>
<clipPath id="lensclip"><path d="${lensPath(v, 0)}"/></clipPath>
</defs>`;
}
function page(view, st, pal) {
  return `<!doctype html><html><head><meta charset="utf-8"><style>@font-face{font-family:TW;src:url('${FONT}TitilliumWeb-SemiBold.ttf');font-weight:600}@font-face{font-family:TW;src:url('${FONT}TitilliumWeb-Bold.ttf');font-weight:700}html,body{margin:0;background:#000}</style></head><body>` +
    `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${defs(view)}${dash(view, st, pal)}</svg></body></html>`;
}

const base = { max: 9, redFrom: 7.5, shift: 7500, idle: 850, hpScale: 500 };
const STATES = {
  s01_idle: { ...base, rpm: 850, gear: 'N', speed: 0, g: 0.0, thr: 0, brk: 0, slip: 0, pwr: 0, boost: 0.25 },
  s02_cruise: { ...base, rpm: 5200, gear: 4, speed: 118, g: 0.2, thr: 0.8, brk: 0, slip: 4, pwr: 0.64, boost: 0.82, hpScale: 500 },
  s03a_stage: { ...base, brand: 'porsche', rpm: 8280, gear: 4, speed: 141, g: 0.3, thr: 1, brk: 0, slip: 2, pwr: 0.9, boost: 0.9 },
  s03b_limit_on: { ...base, rpm: 8990, gear: 4, speed: 152, g: 0.3, thr: 1, brk: 0, slip: 2, pwr: 0.95, boost: 0.92, limiter: true, phase: 'on' },
  s03c_limit_off: { ...base, rpm: 8990, gear: 4, speed: 152, g: 0.3, thr: 1, brk: 0, slip: 2, pwr: 0.95, boost: 0.92, limiter: true, phase: 'off' },
  s06a_real_shift: { ...base, brand: 'porsche', redFrom: 8.25, shift: 8439, limit: 8.7, rpm: 8500, gear: 5, speed: 149, g: 0.0, thr: 1, brk: 0, slip: 0, pwr: 0.82, boost: 0.87 },
  s06b_real_limit: { ...base, brand: 'porsche', redFrom: 8.25, shift: 8439, limit: 8.7, rpm: 8680, gear: 5, speed: 152, g: 0.0, thr: 1, brk: 0, slip: 0, pwr: 0.82, boost: 0.87, limiter: true, phase: 'on' },
  s04_drift: { ...base, brand: 'porsche', rpm: 4100, gear: 3, speed: 64, g: 1.1, thr: 0.3, brk: 0.7, slip: 32, pwr: 0.2, boost: 0.3 },
  s05_gear10: { ...base, brand: 'name', rpm: 6100, gear: 10, speed: 212, g: 0.1, thr: 0.9, brk: 0, slip: 1, pwr: 0.8, boost: 0.85, hpScale: 1000 },
};
for (const [k, st] of Object.entries(STATES)) {
  writeFileSync(`${OUT}/cockpit_${k}.html`, page('cockpit', st, PALETTES.a70));
  writeFileSync(`${OUT}/hood_${k}.html`, page('hood', st, PALETTES.a70));
}
for (const p of Object.keys(PALETTES)) writeFileSync(`${OUT}/key_${p}.html`, page('cockpit', STATES.s02_cruise, PALETTES[p]));
console.log('ok', Object.keys(STATES).length * 2 + 4);
