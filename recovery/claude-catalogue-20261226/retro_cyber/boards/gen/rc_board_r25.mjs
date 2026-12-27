// RetroCyber rework board R2.5 generator (scratch tool, not a repo file).
// R2.5 = R2.4 with three things put right against the bench photo, whose print is upright on the real part and so shows
// how far the camera leans each place: (1) all four gauges lean 15 degrees (fuel 12.7, temperature -15.0, oil 16.1,
// turbo 17.3 after that correction; R2.4 had the pedals at 7 and slip at -8); (2) the temperature gauge is mirrored:
// long ticks on its left line, the cells at the right one, its figure at the left of the foot; (3) the white rule steps
// up between the temperature and the oil gauge, by 1.5 label caps (R2.4: before the temperature gauge, by 0.6).
// R2.4 = R2.3 with print at 0.25 (Lead . Design, 2026-12-22 08:14) and finding F4 of issue #102: the power and boost
// scales' figures at cap 18 (a figure that changes needs 17.7 px) with their unit at 14; the boost gauge 4 px right in
// the cockpit view, so a four-digit power scale keeps clear of it.
// R2.3 = R2.2 with the real digits' proportions (fitted on the bench photo and car B: 0.70 of the cap wide, 0.95
// pitch, stroke 0.11, slant 8.5 degrees; R2.2 drew 0.54, 0.76, 0.13, 9), and the frames at the real meter's level
// (Lead . Design, 2026-12-22: 0.50, the tach's 0.80 at the shift).
// R2.2 = R2.1 with the real meter's colours (four photos of three cars): everything live is one blue-green,
// every frame, scale and tick is lime, the units are lit phosphor; and its proportions: one bar per 100 rpm
// centred on its rpm, ticks hanging to the bars, bars half as tall again at the top end, two-sided gauge frames
// (short ticks one side, long the other), labels over the white rule.
// R2.1 = R2 (R0 PASS 2026-12-16)
// with: the real logo dials left-aligned in a zone they read in at 1:1, the legend lower to make
// room, the slants' scale figures centred over their own slant, print at 0.195 and a dimmer lens reflection (4.5:1 for print under its peak), even cells
// (a real tube's cells are evenly lit to a crisp edge), lens bounds as the code's.
// Toyota Supra A70 Panoramic Digital Meter, reworked against issue #102.
// Usage: node rc_board_r1.mjs <outdir>   -> one 3840x2160 HTML per state, dash at its true 4K anchor.
import { writeFileSync, mkdirSync } from 'node:fs';
const OUT = process.argv[2];
mkdirSync(OUT, { recursive: true });
const FONT = 'file:///C:/Users/Terry/Documents/FOV%20and%20Dash%20digtal%20clusters/assets/fonts/';
const f2 = (n) => (+n).toFixed(2);

// ---- levels (relative luminance in comments) ----
const PRINT = '#898989';        // static print 0.25
const LOGOS = 'file:///C:/Users/Terry/Documents/FOV%20and%20Dash%20digtal%20clusters/assets/logos/';
const DIALS = { toyota: [1024, 758], porsche: [1024, 128], bmw: [1024, 1024], ferrari: [1024, 276] };
const RED_STATIC = '#A82616';   // static red-zone arc ~0.09
const MOULD = ['#3A3A3F', '#1C1C20', '#0E0E10']; // graphite moulding (static, <= 0.05)
const PALETTES = {
  // frame: the lit scales and gauge frames (static, 0.185); unit: MPH, G and the held "0." (static, 0.185)
  a70:   { name: 'A70 (default)', bar: '#2EC89A', barCore: '#54D9AF', driven: '#8CFFDC', dig: '#3CE8B4', digCore: '#9AF8DA', gear: '#FFB84A', gearCore: '#FFD890', frame: '#8CCF28', frameLit: '#ADFE33', unit: '#2A866A' },
  dark: { name: 'A70, Face light Dark', bar: '#2EC89A', barCore: '#54D9AF', driven: '#8CFFDC', dig: '#3CE8B4', digCore: '#9AF8DA', gear: '#FFB84A', gearCore: '#FFD890', frame: '#588511', frameLit: '#ADFE33', unit: '#2A866A' },
  lime:  { name: 'Lime tube', bar: '#8CB838', barCore: '#B4E05A', driven: '#CBFF63', dig: '#3CE8B4', digCore: '#9AF8DA', gear: '#FFB84A', gearCore: '#FFD890', frame: '#8CCF28', frameLit: '#ADFE33', unit: '#2A866A' },
  amber: { name: 'Amber filter', bar: '#E89A2E', barCore: '#FFC060', driven: '#FFD28C', dig: '#FFB040', digCore: '#FFD890', gear: '#7CE8FF', gearCore: '#C8F6FF', frame: '#FFAA33', frameLit: '#FFE59A', unit: '#9C6A24' },
  ice:   { name: 'Ice-blue filter', bar: '#5AB8F0', barCore: '#9AD8FF', driven: '#B4E4FF', dig: '#7CD8FF', digCore: '#C8F0FF', gear: '#FFB84A', gearCore: '#FFD890', frame: '#6CC4F2', frameLit: '#C6EDFF', unit: '#437BA0' },
};
const TIP = '#E8FFF4';
const CUE_HOT = '#FFD8C8', CUE_GLOW = '#FF4A2A', CUE_DIM = '#C83020';

// ---- geometry, local px round the anchor ----
const LEAN = 0.27; // tan 15.1 degrees, every gauge's
const COLS = { n: 10, marks: [0, 0.25, 0.5, 0.75, 1] };
const VIEWS = {
  cockpit: {
    anchor: [1920, 1835], lens: [-698, -298, 698, 210], r: 36, strip: -172, hump: [-550, 340], ring: 22,
    tach: { x0: -470, x1: 300, yl: -138, yr: -150, sag: 30, tick: 20, gap: 3, band: [38, 54], foot: 6, num: 28, cueUp: 8, cueDn: 20 },
    label: { x: -470, y: -222, cap: 18 }, logo: [-470, -288, -70, -244],
    thr: { x: -676, y0: -108, y1: 136, w: 50, lean: LEAN, gap: 4, ...COLS }, brk: { x: -612, y0: -108, y1: 136, w: 50, lean: LEAN, gap: 4, ...COLS },
    slip: { x: 388, y0: -114, y1: 114, w: 50, lean: -LEAN, gap: 4, n: 10, marks: [0, 0.5, 1] },
    power: { x: 460, y0: -114, y1: 114, w: 48, lean: LEAN, gap: 4, n: 11, marks: [0, 0.5, 1] },
    boost: { x: 556, y0: -114, y1: 114, w: 48, lean: LEAN, gap: 4, n: 11, marks: [0, 1 / 3, 1] },
    unit: 24, speed: { x: -286, y: 124, cap: 108 }, gear: { x: 142, y: 124, cap: 182, wide: [101, 122] }, gread: { x: -470, y: 124, cap: 62 },
    rule: 190, step: 453, labelY: 172, labelCap: 16, figCap: 16, topCap: 18, unitCap: 14, icon: 28, right: [352, 437, 565],
  },
  hood: {
    anchor: [1920, 1760], lens: [-862, -202, 862, 150], r: 30, strip: -140, hump: [-722, 442], ring: 18,
    tach: { x0: -640, x1: 400, yl: -82, yr: -92, sag: 22, tick: 14, gap: 3, band: [28, 40], foot: 5, num: 24, cueUp: 8, cueDn: 14 },
    label: { x: -640, y: -165, cap: 15 }, logo: [-440, -190, -130, -154],
    thr: { x: -848, y0: -88, y1: 88, w: 50, lean: LEAN, gap: 3, ...COLS }, brk: { x: -784, y0: -88, y1: 88, w: 50, lean: LEAN, gap: 3, ...COLS },
    slip: { x: 486, y0: -90, y1: 88, w: 50, lean: -LEAN, gap: 3, n: 10, marks: [0, 0.5, 1] },
    power: { x: 578, y0: -90, y1: 66, w: 78, lean: LEAN, gap: 3, n: 11, marks: [0, 0.5, 1] },
    boost: { x: 702, y0: -90, y1: 66, w: 78, lean: LEAN, gap: 3, n: 11, marks: [0, 1 / 3, 1] },
    unit: 20, speed: { x: -390, y: 92, cap: 96 }, gear: { x: 240, y: 92, cap: 118, wide: [216, 94] }, gread: { x: -640, y: 92, cap: 54 },
    rule: 134, step: 570, labelY: 122, labelCap: 16, figCap: 16, topCap: 18, unitCap: 14, icon: 24, right: [466, 582, 714],
  },
};

// ---- seven-segment digits (one segment set for speed, gear and G: F5, F14) ----
const SEG = { '0': 'abcdef', '1': 'bc', '2': 'abdeg', '3': 'abcdg', '4': 'bcfg', '5': 'acdfg', '6': 'acdefg', '7': 'abc', '8': 'abcdefg', '9': 'abcdfg', 'N': 'abcef', 'R': 'eg', '-': 'g', ' ': '' };
function digit(x, y, cap, ch, col, core, ghost = true, point = false, halo = 0.55) {
  // x,y = bottom-left of the digit cell; slanted 9 degrees like the A70's speed.
  const h = cap, w = cap * 0.70, t = cap * 0.11, g = t * 0.18, L = t / 2, Rr = w - t / 2, T = t / 2, M = h / 2, B = h - t / 2;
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
  let s = `<g transform="translate(${f2(x)} ${f2(y - h)}) skewX(-8.5)">`;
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
  const pitch = cap * 0.95;
  let s = '';
  const padded = str.padStart(cells, ' ');
  for (let i = 0; i < cells; i++) {
    const ch = padded[i];
    s += digit(x + i * pitch, y, cap, ch === '.' ? ' ' : ch, col, core, ghost);
  }
  return s;
}
const txt = (x, y, size, str, o = {}) => `<text x="${f2(x)}" y="${f2(y)}" font-family="${o.f || 'PR'}" font-weight="${o.f ? 400 : o.w || 700}" font-size="${size / (o.f ? 0.715 : 0.727)}" fill="${o.fill || PRINT}" text-anchor="${o.anchor || 'start'}" letter-spacing="${o.ls || 0.5}">${str}</text>`;

// ---- pictograms (F12): A70 line style, print level ----
function icon(kind, x, y, s) {
  const st = `fill="none" stroke="${PRINT}" stroke-width="${f2(s * 0.09)}" stroke-linecap="round" stroke-linejoin="round"`;
  const k = s / 20; const T = (d) => `<path transform="translate(${f2(x)} ${f2(y)}) scale(${f2(k)})" d="${d}" ${st.replace(/stroke-width="[^"]+"/, `stroke-width="${f2(2.2)}"`)}/>`;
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
  const t = v.tach, { X, Y } = tachPath(v), W = t.x1 - t.x0;
  const max = st.max, n = max * 10, shift = st.shift / 1000, limit = st.limit; // one bar per 100 rpm
  const high = (u) => t.band[0] + (t.band[1] - t.band[0]) * u;
  const foot = (u) => Y(u) + t.tick + t.gap + high(u) + t.foot;
  const hot = shifted(st) && !st.limiter, frame = hot ? pal.frameLit : pal.frame;
  let s = '';
  // the scale arc: lime, red from the shift point to the end; ticks hang from it, thousands double width
  const steps = 360;
  let arcG = '', arcR = '', base = '';
  for (let i = 0; i < steps; i++) {
    const u0 = i / steps, u1 = (i + 1) / steps, seg = `M${f2(X(u0))},${f2(Y(u0))} L${f2(X(u1))},${f2(Y(u1))} `;
    if (u0 * max >= shift) arcR += seg; else arcG += seg;
  }
  for (let i = 0; i <= steps; i++) { const u = i / steps; base += `${i ? 'L' : 'M'}${f2(X(u))},${f2(foot(u))} `; }
  s += `<path d="${arcG}" stroke="${frame}" stroke-width="3" fill="none"/><path d="${arcR}" stroke="${RED_STATIC}" stroke-width="3" fill="none"/>`;
  s += `<path d="${base}" stroke="${frame}" stroke-width="3" fill="none"/>`;
  const line = (u, y0, y1, w, c) => `<line x1="${f2(X(u))}" y1="${f2(y0)}" x2="${f2(X(u))}" y2="${f2(y1)}" stroke="${c}" stroke-width="${w}"/>`;
  for (let k = 0; k <= max * 2; k++) {
    const u = k / (max * 2), major = k % 2 === 0, c = k / 2 >= shift ? RED_STATIC : frame, w = major ? 6 : 3;
    s += line(u, Y(u) - 1.5, Y(u) + t.tick, w, c) + line(u, foot(u) - 5, foot(u) + 1.5, w, frame);
    if (major) s += txt(X(u), Y(u) - t.cueUp - 10, t.num, String(k / 2), { anchor: 'middle', ls: 0 });
  }
  s += line(limit / max, Y(limit / max) - 1.5, Y(limit / max) + t.tick, 6, RED_STATIC);   // the limiter mark (RL15)
  // bars: bar i stands on i x 100 rpm; those an idling engine always lights stay at the static level (F24)
  const bw = (W / n) * 0.68, idle = Math.floor(st.idle / 100), x = st.rpm / 100;
  let ghost = '', held = '', lit = '', duty = '';
  for (let i = 0; i <= n; i++) {
    const u = i / n, r = `<rect x="${f2(X(u) - bw / 2)}" y="${f2(Y(u) + t.tick + t.gap)}" width="${f2(bw)}" height="${f2(high(u))}"/>`;
    if (i <= x) { if (i < idle) held += r; else lit += r; } else if (i - 1 < x && x - Math.floor(x) > 0.02) duty += r; else ghost += r;
  }
  s += `<g fill="${pal.bar}" fill-opacity="0.07">${ghost}</g><g fill="${pal.unit}">${held}</g><g fill="url(#mesh)">${held}</g>`;
  const barOp = st.limiter ? 0.65 : 1;
  if (lit) s += litGroup(lit, pal.bar, pal.barCore, 6, barOp, hot ? 1 : 0.55, hot ? pal.driven : null);
  if (duty) s += litGroup(duty, pal.bar, pal.barCore, 6, barOp * 0.45);
  // shift and limiter cue: the arc's red part from the shift point to the limiter, in even segments near 250 rpm
  const span = limit - shift, segs = Math.max(2, Math.round(span * 4));
  let cueOn = '', cueGap = '', cueTip = '';
  for (let j = 0; j < segs; j++) {
    const r0 = shift + (span * j) / segs, g = 1.5 / W, u0 = r0 / max + g, u1 = (r0 + span / segs) / max - g, k = 8;
    let d = '';
    for (let q = 0; q <= k; q++) { const u = u0 + ((u1 - u0) * q) / k; d += `${q ? 'L' : 'M'}${f2(X(u))},${f2(Y(u) - t.cueUp)} `; }
    for (let q = k; q >= 0; q--) { const u = u0 + ((u1 - u0) * q) / k; d += `L${f2(X(u))},${f2(Y(u) + t.cueDn)} `; }
    const p = `<path d="${d}Z"/>`;
    if (st.limiter && j === segs - 1) cueTip += p;                           // only the last segment strobes
    else if (st.limiter && segs >= 3 && j === segs - 2) cueGap += p;         // one dim segment beside it
    else if (shifted(st)) cueOn += p;
  }
  if (cueOn) s += `<g><g fill="${CUE_GLOW}" filter="url(#glow3)" opacity="0.95">${cueOn}</g><g fill="${CUE_GLOW}" filter="url(#glow1)" opacity="0.9">${cueOn}</g><g fill="${CUE_GLOW}">${cueOn}</g><g fill="${CUE_HOT}" filter="url(#core)" opacity="0.9">${cueOn}</g></g>`;
  if (cueGap) s += `<g fill="${CUE_DIM}" opacity="0.85">${cueGap}</g>`;
  if (cueTip) {
    if (st.phase === 'off') s += `<g fill="${CUE_DIM}" opacity="0.85">${cueTip}</g>`;     // dim-lit, never dark (F28)
    else s += `<g><g fill="${TIP}" filter="url(#glow1)" opacity="0.7">${cueTip}</g><g fill="${TIP}">${cueTip}</g></g>`;
  }
  return s;
}

// ---- side gauges (W4, W7) ----
// Every side gauge is the A70's: two leaning lines, short ticks inward on the left, long on the right, cells between;
// the one that leans left (the temperature gauge) is its mirror image.
const at = (g, y) => g.x + g.lean * (g.y1 - y);
function gauge(g, lit, pal) {
  const h = (g.y1 - g.y0 - (g.n - 1) * g.gap) / g.n;
  let ghost = '', on = '';
  for (let i = 0; i < g.n; i++) {
    const yb = g.y1 - i * (h + g.gap), yt = yb - h, m = g.lean < 0, a = g.w * (m ? 0.31 : 0.12), b = g.w * (m ? 0.88 : 0.69);
    const p = `<polygon points="${f2(at(g, yb) + a)},${f2(yb)} ${f2(at(g, yb) + b)},${f2(yb)} ${f2(at(g, yt) + b)},${f2(yt)} ${f2(at(g, yt) + a)},${f2(yt)}"/>`;
    if (i < lit) on += p; else ghost += p;
  }
  let s = `<g fill="${pal.bar}" fill-opacity="0.07">${ghost}</g>` + (on ? litGroup(on, pal.bar, pal.barCore, 5) : '');
  const top = g.y0 - 3, bot = g.y1 + 3, fr = [0, g.w].map((d) => `M${f2(at(g, bot) + d)},${f2(bot)} L${f2(at(g, top) + d)},${f2(top)}`).join(' ');
  s += `<path d="${fr}" stroke="${pal.frame}" stroke-width="3" fill="none"/>`;
  for (const m of g.marks) {
    const end = m === 0 || m === 1, w = end ? 7 : 5, y = m === 0 ? bot - w / 2 : m === 1 ? top + w / 2 : bot - m * (bot - top), x = at(g, y);
    const [near, far, dir] = g.lean < 0 ? [x + g.w, x, 1] : [x, x + g.w, -1]; // short ticks on the near line, long ones on the far one, all inward
    s += `<path d="M${f2(near)},${f2(y)} L${f2(near - dir * Math.max(4, g.w * 0.08))},${f2(y)} M${f2(far)},${f2(y)} L${f2(far + dir * g.w * 0.26)},${f2(y)}" stroke="${pal.frame}" stroke-width="${w}" fill="none"/>`;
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
  s += `<path d="${lensPath(v, 2)}" fill="none" stroke="url(#rim)" stroke-width="3"/>`;
  return s + `</g>`;
}

function logo(v, brand = 'toyota') {
  if (!v.logo) return '';
  const [x0, y0, x1, y1] = v.logo, pad = Math.min(x1 - x0, y1 - y0) * 0.12;
  // The driver's own name in place of a brand: left-aligned, the kit's wordmark style.
  if (brand === 'name') return txt(x0, (y0 + y1) / 2 + (y1 - y0) * 0.25, (y1 - y0) * 0.5, 'TJX', { f: 'WD', ls: 2 });
  // The kit's fit (aspect kept, 12 % padding), then moved to the legend's left edge.
  if (brand === 'toyota') {
    const h = (y1 - y0) * 0.84, k = h / 464, r = [154, 29, 870, 493]; // the emblem's box inside toyota_dial.png
    return `<clipPath id="emb"><rect x="${x0}" y="${y0}" width="${f2((r[2] - r[0]) * k)}" height="${f2(h)}"/></clipPath><g clip-path="url(#emb)"><image href="${LOGOS}toyota_dial.png" x="${f2(x0 - r[0] * k)}" y="${f2(y0 - r[1] * k)}" width="${f2(1024 * k)}" height="${f2(758 * k)}" filter="url(#print)"/></g>`;
  }
  const [iw, ih] = DIALS[brand], k = Math.min((x1 - x0 - 2 * pad) / iw, (y1 - y0 - 2 * pad) / ih);
  const w = iw * k, h = ih * k, cy = (y0 + y1) / 2 - (y1 - y0) * 0.02;
  return `<image href="${LOGOS}${brand}_dial.png" x="${f2(x0 - 29 * k)}" y="${f2(cy - h / 2)}" width="${f2(w)}" height="${f2(h)}" filter="url(#print)"/>`;
}

function dash(view, st, pal) {
  const v = VIEWS[view];
  let s = `<g transform="translate(${v.anchor[0]} ${v.anchor[1]})">`;
  s += housing(v);
  s += `<g clip-path="url(#lensclip)"><rect x="${v.lens[0]}" y="${v.lens[1]}" width="${v.lens[2] - v.lens[0]}" height="${(v.lens[3] - v.lens[1]) * 0.42}" fill="url(#refl)"/></g>`;
  s += logo(v, st.brand);
  s += txt(v.label.x, v.label.y, v.label.cap, 'TACH ×1000r/min', {});
  s += tach(v, st, pal);
  // G readout (TWIN TRIP's place): filled segments at the side gauges' level; "0." held at print level (F24)
  const g = v.gread, gp = g.cap * 0.76, gi = Math.floor(st.g), gt = Math.round((st.g - gi) * 10);
  s += digit(g.x, g.y, g.cap, String(gi), gi === 0 ? pal.unit : pal.dig, gi === 0 ? pal.unit : pal.digCore, true, true);
  s += digit(g.x + g.cap * 0.95, g.y, g.cap, String(gt), pal.dig, pal.digCore);
  s += txt(g.x + g.cap * 1.68, g.y, v.unit, 'G', { fill: pal.unit, w: 600 });
  // speed, ghost 888
  const sp = v.speed;
  s += number(sp.x, sp.y, sp.cap, String(st.speed), pal.dig, pal.digCore, 3);
  s += txt(sp.x + sp.cap * 2.6, sp.y, v.unit, 'MPH', { fill: pal.unit, w: 600 });
  // gear: amber tube, same segment set as the speed; two cells from 10 (F6)
  const gr = v.gear;
  if (String(st.gear).length > 1) s += number(gr.wide[0], gr.y, gr.wide[1], String(st.gear), pal.gear, pal.gearCore, 2);
  else s += digit(gr.x, gr.y, gr.cap, String(st.gear), pal.gear, pal.gearCore, true, false, shifted(st) ? 1 : 0.55);
  // side gauges
  const frac = (g, f) => Math.round(Math.max(0, Math.min(1, f)) * g.n);
  s += gauge(v.thr, frac(v.thr, st.thr), pal) + gauge(v.brk, frac(v.brk, st.brk), pal) + gauge(v.slip, frac(v.slip, st.slip / 45), pal);
  s += gauge(v.power, frac(v.power, st.pwr), pal) + gauge(v.boost, frac(v.boost, st.boost), pal);
  for (const [q, n] of [[v.thr, 'thr'], [v.brk, 'brk']]) s += icon(n, at(q, q.y0) + q.w / 2 - v.icon / 2, q.y0 - 10 - v.icon, v.icon);
  // figures: over the slip gauge and at its foot, over the two slants, and the boost gauge's 0
  const fig = (x, y, str, o = {}) => txt(x, y, v.figCap, str, { ls: 0, ...o }), cap = v.figCap, sl = v.slip, bo = v.boost;
  s += txt(at(sl, sl.y0) + sl.w / 2, sl.y0 - 14, v.topCap, '45°', { ls: 0, anchor: 'middle' }) + fig(at(sl, sl.y1) - 7, sl.y1 + 3, '0', { anchor: 'end' });
  // the two scales' ends: the figure at topCap, its unit smaller beside it, centred together over their gauge
  const W = { '0': 0.9285, HP: 1.9188, psi: 2.011 }; // widths in caps (Inter 700, opsz 14)
  for (const [q, val, unit] of [[v.power, String(st.hpScale), 'HP'], [bo, '20', 'psi']]) {
    const w1 = val.length * W['0'] * v.topCap, w = w1 + 5 + W[unit] * v.unitCap, x = at(q, q.y0) + q.w / 2 - w / 2, y = q.y0 - 14;
    s += txt(x, y, v.topCap, val, { ls: 0 }) + txt(x + w1 + 5, y, v.unitCap, unit, { ls: 0 });
  }
  const zy = bo.y1 + 3 - (bo.y1 - bo.y0 + 6) / 3;
  s += fig(at(bo, zy) + bo.w + 7, zy + cap / 2, '0');
  // labels, then the A70's white rule under them, both stepping up between the slip and the power gauge
  const [lx0, , lx1] = v.lens, ly = v.labelY, ry = v.rule, up = v.labelCap * 1.5, ic = v.labelCap * 1.75, lab = (x, y, str) => txt(x, y, v.labelCap, str, {});
  s += `<path d="M${lx0 + 24},${ry} L${f2(v.step - up)},${ry} L${v.step},${f2(ry - up)} L${lx1 - 24},${f2(ry - up)}" stroke="${PRINT}" stroke-width="2.5" fill="none"/>`;
  s += lab(v.thr.x, ly, 'THR') + lab(v.brk.x, ly, 'BRK') + lab(g.x, ly, 'G-LOAD') + lab(sp.x + sp.cap * 1.3 - v.labelCap * 2.2, ly, 'SPEED') + lab(gr.x + gr.cap * 0.27 - v.labelCap * 1.75, ly, 'GEAR');
  for (const [k, n, str] of [[0, 'slip', 'SLIP'], [1, 'pwr', 'POWER'], [2, 'boost', 'BOOST']]) { const y = k ? ly - up : ly; s += icon(n, v.right[k], y - ic * 0.8, ic) + lab(v.right[k] + ic + 4, y, str); }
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
<filter id="print" color-interpolation-filters="sRGB"><feColorMatrix type="matrix" values="0.537 0 0 0 0 0 0.537 0 0 0 0 0 0.537 0 0 0 0 0 1 0"/></filter>
<filter id="core" x="-20%" y="-20%" width="140%" height="140%"><feMorphology operator="erode" radius="1.6"/><feGaussianBlur stdDeviation="0.8"/></filter>
<linearGradient id="mould" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${MOULD[0]}"/><stop offset="0.35" stop-color="${MOULD[1]}"/><stop offset="1" stop-color="${MOULD[2]}"/></linearGradient>
<linearGradient id="refl" x1="0" y1="0" x2="0.6" y2="1"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset="0.45" stop-color="#C8D4DC" stop-opacity="0.073"/><stop offset="0.62" stop-color="#C8D4DC" stop-opacity="0.014"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
<linearGradient id="rim" x1="0" y1="0" x2="1" y2="0.3"><stop offset="0" stop-color="#7A8890" stop-opacity="0.55"/><stop offset="0.3" stop-color="#2A3034" stop-opacity="0.4"/><stop offset="0.7" stop-color="#20262A" stop-opacity="0.3"/><stop offset="1" stop-color="#6A7880" stop-opacity="0.5"/></linearGradient>
<clipPath id="lensclip"><path d="${lensPath(v, 0)}"/></clipPath>
</defs>`;
}
function page(view, st, pal) {
  return `<!doctype html><html><head><meta charset="utf-8"><style>@font-face{font-family:PR;src:url('${FONT}inter/Inter%5Bopsz,wght%5D.ttf');font-weight:100 900}@font-face{font-family:WD;src:url('${FONT}michroma/Michroma-Regular.ttf')}text{font-optical-sizing:none;font-variation-settings:'opsz' 14}html,body{margin:0;background:#000}</style></head><body>` +
    `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${defs(view)}${dash(view, st, pal)}</svg></body></html>`;
}

// the review car: limiter 8,700, automatic shift point 8,439; s03a shows a driver's own early shift point
const base = { max: 9, shift: 8439, limit: 8.7, idle: 850, hpScale: 500, brand: 'porsche' };
const STATES = {
  s01_idle: { ...base, rpm: 850, gear: 'N', speed: 0, g: 0.0, thr: 0, brk: 0, slip: 0, pwr: 0, boost: 0.33 },
  s02_cruise: { ...base, rpm: 5240, gear: 4, speed: 118, g: 0.2, thr: 0.8, brk: 0, slip: 4, pwr: 0.64, boost: 0.82 },
  s03a_stage: { ...base, shift: 7500, rpm: 8280, gear: 4, speed: 141, g: 0.3, thr: 1, brk: 0, slip: 2, pwr: 0.9, boost: 0.9 },
  s06a_shift: { ...base, rpm: 8500, gear: 5, speed: 149, g: 0.0, thr: 1, brk: 0, slip: 0, pwr: 0.82, boost: 0.87 },
  s06b_limit_on: { ...base, rpm: 8680, gear: 5, speed: 152, g: 0.0, thr: 1, brk: 0, slip: 0, pwr: 0.82, boost: 0.87, limiter: true, phase: 'on' },
  s06c_limit_off: { ...base, rpm: 8680, gear: 5, speed: 152, g: 0.0, thr: 1, brk: 0, slip: 0, pwr: 0.82, boost: 0.87, limiter: true, phase: 'off' },
  s04_drift: { ...base, rpm: 4100, gear: 3, speed: 64, g: 1.1, thr: 0.3, brk: 0.7, slip: 32, pwr: 0.2, boost: 0.3 },
  s02_toyota: { ...base, brand: 'toyota', rpm: 5240, gear: 4, speed: 118, g: 0.2, thr: 0.8, brk: 0, slip: 4, pwr: 0.64, boost: 0.82 },
  s08_rev12: { ...base, max: 12, shift: 11500, limit: 11.8, rpm: 9640, gear: 3, speed: 96, g: 0.4, thr: 1, brk: 0, slip: 3, pwr: 0.9, boost: 0.33, hpScale: 200 },
  s09_power1500: { ...base, rpm: 8280, gear: 6, speed: 187, g: 0.1, thr: 1, brk: 0, slip: 1, pwr: 0.9, boost: 0.9, hpScale: 1500 },
  s05_gear10: { ...base, brand: 'name', rpm: 6100, gear: 10, speed: 212, g: 0.1, thr: 0.9, brk: 0, slip: 1, pwr: 0.8, boost: 0.85, hpScale: 1000 },
};
for (const [k, st] of Object.entries(STATES)) {
  writeFileSync(`${OUT}/cockpit_${k}.html`, page('cockpit', st, PALETTES.a70));
  writeFileSync(`${OUT}/hood_${k}.html`, page('hood', st, PALETTES.a70));
}
for (const p of Object.keys(PALETTES)) writeFileSync(`${OUT}/key_${p}.html`, page('cockpit', STATES.s02_cruise, PALETTES[p]));
console.log('ok', Object.keys(STATES).length * 2 + 4);
