// SkylineR34Mfd board v4.2: 4K SVG boards (3840x2160), drawn offline.
//   node gen42.mjs            writes svg\*.svg
//   visual-review render-svg svg\*.svg --out png
// Cockpit anchor (1920, 1835); envelope 1440x560 from (1200, 1515).
//
// What v4.2 changes on v4.1 (Lead · Design, 2026-12-22, rulings 175 and 176, rule D, rule F):
// the car's own bent rev scale, plain holes with a black wall, white 8 to 10 with red ticks only,
// two dials of one size with the black lamp bay between them, the mile face, upright grain.
// Every size of the two meters is a share of R, the radius of a dial's hole, measured on
// stock_cluster_straight_on_lit_qest.jpg (measure\*.py) and on the two close-ups.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const OUT = path.dirname(fileURLToPath(import.meta.url));
const AX = 1920, AY = 1835;
const X = (x) => AX + x, Y = (y) => AY + y;
const f = (v) => +v.toFixed(2);
const rad = (d) => (d * Math.PI) / 180;
const pt = (cx, cy, r, deg) => [cx + r * Math.cos(rad(deg)), cy + r * Math.sin(rad(deg))];
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
const mix = (a, b, t) => a + (b - a) * t;

// ---------- colour (relative luminance in linear light) ----------
const s2l = (c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const l2s = (c) => (c <= 0.0031308 ? c * 12.92 : 1.055 * c ** (1 / 2.4) - 0.055);
const parse = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255);
const hex = (rgb) => '#' + rgb.map((c) => Math.round(clamp(c, 0, 1) * 255).toString(16).padStart(2, '0')).join('').toUpperCase();
const lum = (h) => { const [r, g, b] = parse(h).map(s2l); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
/** `h` moved in linear light to luminance `l` (hue kept). */
const at = (h, l) => { const k = l / Math.max(1e-6, lum(h)); return hex(parse(h).map((v) => l2s(clamp(s2l(v) * k, 0, 1)))); };
/** `h` at `k` of its linear intensity. */
const dim = (h, k) => hex(parse(h).map((v) => l2s(s2l(v) * k)));
const blend = (a, b, t) => { const p = parse(a).map(s2l), q = parse(b).map(s2l); return hex(p.map((v, i) => l2s(mix(v, q[i], t)))); };

// ---------- levels ----------
// Print copies night_stock_meters_bulbs_kanibari.jpg: #ACB1B7 there is 0.45. One constant level,
// inside Lead · Design's 0.75 for a part that copies a named photo (ruling of 2026-12-22 07:40).
const PRINT = 0.45, FINE = 0.17, STATIC = 0.19;
const PRESETS = {
  StockNight: { face: '#070607', print: at('#ACB1B7', PRINT), fine: at('#ACB1B7', FINE), needle: '#FF3A34', lcd: '#E9DDF2', glass: '#0B0A14', glow: 0.5, name: 'Stock night' },
  StockDay: { face: '#0E0E10', print: at('#FFFFFF', 0.6), fine: at('#FFFFFF', FINE), needle: '#F0492E', lcd: '#F4F7FB', glass: '#0A0B0E', glow: 0.2, name: 'Stock day' },
  NismoBlack: { face: '#0B0B0B', print: at('#F2E85A', PRINT), fine: at('#F2E85A', FINE), needle: '#F0402A', lcd: '#FFE7A0', glass: '#0D0B06', glow: 0.35, name: 'Nismo black' },
  NismoWhite: { face: at('#E8E8EA', 0.3), print: '#0A0A0A', fine: '#3E3E42', needle: '#D41E2A', lcd: '#F4F7FB', glass: '#0A0B0E', glow: 0, name: 'Nismo white', paper: true },
};
const C = {
  red: '#FF3226', warning: '#FF2D3A', amber: '#FFB020', go: '#2BE37A', ink: '#F4F7FB', hot: '#FFFFFF',
  hair: at('#8A90A0', 0.17), hairDim: '#262B40', legend: at('#9AA0AC', 0.19), key: 'key',
};

// ---------- geometry ----------
const R = 207;                       // the hole of each dial, both one size
const AXIS = -40;                    // the dials' centre line
const MID = 233;                     // half-way between the dials
const HALF = 1.19;                   // half the centre distance, in R (2.38 R on the photo)
const TX = MID - HALF * R, SX = MID + HALF * R;
const D = { wall: 0.03, face: 0.97, out: 0.955, majIn: 0.822, minIn: 0.868, majW: 0.037, minW: 0.021, big: 0.146, small: 0.094 };
const NUM = 'Saira SemiCondensed';
const LIGHT0 = -132;                 // the key light: upper left

// ---------- svg helpers ----------
let defs = [], ids = new Set();
const def = (id, body) => { if (!ids.has(id)) { ids.add(id); defs.push(body.replaceAll('$ID', id)); } return `url(#${id})`; };
const lin = (id, x1, y1, x2, y2, stops) => def(id, `<linearGradient id="$ID" gradientUnits="userSpaceOnUse" x1="${f(x1)}" y1="${f(y1)}" x2="${f(x2)}" y2="${f(y2)}">${stops.map(([o, c, a]) => `<stop offset="${o}" stop-color="${c}"${a != null ? ` stop-opacity="${a}"` : ''}/>`).join('')}</linearGradient>`);
const radg = (id, cx, cy, r, stops, fx, fy) => def(id, `<radialGradient id="$ID" gradientUnits="userSpaceOnUse" cx="${f(cx)}" cy="${f(cy)}" r="${f(r)}"${fx != null ? ` fx="${f(fx)}" fy="${f(fy)}"` : ''}>${stops.map(([o, c, a]) => `<stop offset="${o}" stop-color="${c}"${a != null ? ` stop-opacity="${a}"` : ''}/>`).join('')}</radialGradient>`);
const T = (x, y, s, capPx, o = {}) => {   // capPx is the height of a capital; (x, y) its centre
  const fs_ = capPx / 0.7, by = y + capPx / 2, k = o.slant ?? 9.5;
  const tf = k ? ` transform="translate(${f(x)} ${f(y)}) skewX(${-k}) translate(${f(-x)} ${f(-y)})"` : '';
  return `<text x="${f(x)}" y="${f(by)}" font-family="${o.family || 'Saira'}" font-weight="${o.weight || 700}" font-size="${f(fs_)}" text-anchor="${o.anchor || 'middle'}" fill="${o.fill || C.ink}"${o.ls ? ` letter-spacing="${o.ls}"` : ''}${o.op != null ? ` fill-opacity="${o.op}"` : ''}${tf}>${s}</text>`;
};
const line = (a, b, w, col, o = {}) => `<line x1="${f(a[0])}" y1="${f(a[1])}" x2="${f(b[0])}" y2="${f(b[1])}" stroke="${col}" stroke-width="${f(w)}" stroke-linecap="${o.cap || 'butt'}"${o.op != null ? ` stroke-opacity="${o.op}"` : ''}${o.filter ? ` filter="url(#${o.filter})"` : ''}/>`;
const arc = (cx, cy, r, a0, a1, w, col, o = {}) => {
  const [x0, y0] = pt(cx, cy, r, a0), [x1, y1] = pt(cx, cy, r, a1);
  return `<path d="M${f(x0)} ${f(y0)} A${f(r)} ${f(r)} 0 ${Math.abs(a1 - a0) > 180 ? 1 : 0} 1 ${f(x1)} ${f(y1)}" fill="none" stroke="${col}" stroke-width="${f(w)}" stroke-linecap="${o.cap || 'butt'}"${o.op != null ? ` stroke-opacity="${o.op}"` : ''}${o.filter ? ` filter="url(#${o.filter})"` : ''}/>`;
};
/** A ring shaded by angle: `fn(deg)` gives the colour of each short piece. */
const conic = (cx, cy, r, w, fn, n = 120) => { let o = ''; for (let i = 0; i < n; i++) { const a = (i * 360) / n; o += arc(cx, cy, r, a, a + 360 / n + 0.5, w, fn(a + 180 / n)); } return o; };
const lobe = (a, a0, p) => Math.max(0, Math.cos(rad(a - a0))) ** p;
const rng = (seed) => () => { seed = (seed * 1664525 + 1013904223) >>> 0; return seed / 4294967296; };

// ---------- the scales ----------
/** The V-Spec's rev scale. E is the end in thousands, k the knee: the first 500 r/min take a
 *  twelfth of a step (2.5 degrees on the car), from there to the knee every 1,000 a half, the rest a
 *  whole one; 250 degrees in all. */
const SWEEP = 250, START = 145;
const knee = (E) => (E === 10 ? 3 : Math.max(1, Math.round(0.3 * E)));
const revAngle = (rpm, E) => {
  const k = knee(E), s = SWEEP / (1 / 3 + (k - 1) / 2 + (E - k)), t = clamp(rpm / 1000, 0, E);
  const low = (q) => (q <= 0.5 ? q / 6 : 1 / 12 + (q - 0.5) / 2);
  const d = s * (low(Math.min(t, k)) + Math.max(t - k, 0));
  return START + d;
};
/** The mile face: the first 10 mph take half a step, every 10 after that a whole one. */
const mphAngle = (v, end) => { const n = end / 10, s = SWEEP / (n - 0.5), t = clamp(v, 0, end) / 10; return START + (t <= 1 ? (t * s) / 2 : s / 2 + (t - 1) * s); };
/** Where an upright figure stands: its box just clear of the tick's inner end. */
const seat = (deg, w, h) => D.majIn - 0.014 - (Math.abs(Math.cos(rad(deg))) * w) / 2 - (Math.abs(Math.sin(rad(deg))) * h) / 2;

// ---------- the binnacle ----------
const ux = (u) => X(MID + u * R), uy = (v) => Y(AXIS + v * R);
const P = (s) => s.replace(/(-?[\d.]+),(-?[\d.]+)/g, (_, a, b) => `${f(ux(+a))} ${f(uy(+b))}`);
// The aluminium panel: the part of the car's panel that holds the two big dials.
const PANEL = P('M-2.00,-0.86 Q-1.985,-0.895 -1.95,-0.91 C-1.70,-1.015 -1.35,-1.09 -0.80,-1.135 Q-0.745,-1.14 -0.715,-1.09 C-0.66,-0.985 -0.60,-0.86 -0.46,-0.855 L0.46,-0.855 C0.60,-0.86 0.66,-0.985 0.715,-1.09 Q0.745,-1.14 0.80,-1.135 C1.35,-1.09 1.70,-1.015 1.95,-0.91 Q1.985,-0.895 2.00,-0.86 C2.12,-0.62 2.31,-0.30 2.31,0.10 C2.31,0.55 2.14,0.90 1.86,1.05 Q1.80,1.085 1.70,1.085 L0.90,1.085 C0.62,1.085 0.46,0.90 0,0.90 C-0.46,0.90 -0.62,1.085 -0.90,1.085 L-1.70,1.085 Q-1.80,1.085 -1.86,1.05 C-2.14,0.90 -2.31,0.55 -2.31,0.10 C-2.31,-0.30 -2.12,-0.62 -2.00,-0.86 Z');
// The car's black shroud and the lip of its hood: what stands round the panel in the wheel delete.
const CASE = P('M-2.353,0.10 C-2.353,-0.42 -2.20,-0.74 -2.03,-0.95 C-1.72,-1.215 -0.88,-1.345 0,-1.345 C0.88,-1.345 1.72,-1.215 2.03,-0.95 C2.20,-0.74 2.353,-0.42 2.353,0.10 C2.353,0.60 2.18,0.955 1.89,1.10 Q1.82,1.135 1.70,1.135 L0.90,1.135 C0.62,1.135 0.46,0.95 0,0.95 C-0.46,0.95 -0.62,1.135 -0.90,1.135 L-1.70,1.135 Q-1.82,1.135 -1.89,1.10 C-2.18,0.955 -2.353,0.60 -2.353,0.10 Z');
const HOOD = P('M-2.318,-0.28 C-2.25,-0.60 -2.14,-0.78 -2.003,-0.92 C-1.70,-1.18 -0.88,-1.308 0,-1.308 C0.88,-1.308 1.70,-1.18 2.003,-0.92 C2.14,-0.78 2.25,-0.60 2.318,-0.28');

function binnacle_board(light) {
  let o = '<g id="Z1 binnacle">';
  const sh = light * 0.35;           // the key light swings with the lateral G
  // Shroud: satin black, a little lighter where the hood's lip catches the sky.
  o += `<path d="${CASE}" fill="${lin('case', 0, uy(-1.35), 0, uy(1.14), [[0, '#17181B'], [0.1, '#0B0B0D'], [0.45, '#060607'], [1, '#040405']])}"/>`;
  o += `<path d="${HOOD}" fill="none" stroke="${lin('hood', ux(-2.3), 0, ux(2.3), 0, [[0, '#0B0B0D', 0], [0.06, '#0F1012', 1], [clamp(0.3 + sh, 0.08, 0.9), at('#8E939C', 0.05), 1], [clamp(0.62 + sh, 0.1, 0.92), '#1B1C20', 1], [0.95, '#0C0C0E', 1], [1, '#0B0B0D', 0]])}" stroke-width="13"/>`;
  o += `<path d="${HOOD}" transform="translate(0 -5.5)" fill="none" stroke="${lin('hoodc', ux(-2.2), 0, ux(2.2), 0, [[0, '#FFFFFF', 0], [clamp(0.3 + sh, 0.05, 0.9), '#FFFFFF', 0.3], [1, '#FFFFFF', 0]])}" stroke-width="1.6"/>`;
  o += `<path d="${HOOD}" transform="translate(0 8)" fill="none" stroke="#000" stroke-opacity="0.8" stroke-width="5" filter="url(#blur3)"/>`;
  // Panel: aluminium. The brushing stands upright, so the light lies across it as a band.
  const clip = def('panelclip', `<clipPath id="$ID"><path d="${PANEL}"/></clipPath>`);
  const m = (l) => at('#A3A4A6', l);
  o += `<path d="${PANEL}" fill="#000" stroke="#000" stroke-width="5"/>`;
  o += `<g clip-path="${clip}">`;
  o += `<rect x="${f(ux(-2.4))}" y="${f(uy(-1.2))}" width="${f(4.8 * R)}" height="${f(2.4 * R)}" fill="${lin('alu', 0, uy(-1.14), 0, uy(1.09), [[0, m(0.02)], [0.12, m(0.065)], [0.26, m(0.16)], [0.36, m(0.235)], [0.46, m(0.175)], [0.62, m(0.095)], [0.82, m(0.055)], [1, m(0.03)]])}"/>`;
  o += grain(light);
  // The light falls off across the panel, away from the key.
  const c0 = clamp(0.34 + sh, 0.02, 0.98);
  o += `<rect x="${f(ux(-2.4))}" y="${f(uy(-1.2))}" width="${f(4.8 * R)}" height="${f(2.4 * R)}" fill="${lin('fall', ux(-2.31), 0, ux(2.31), 0, [[0, '#000', 0.35], [clamp(c0 - 0.16, 0.01, 0.97), '#000', 0.05], [c0, '#000', 0], [clamp(c0 + 0.3, 0.03, 0.985), '#000', 0.2], [1, '#000', 0.42]])}"/>`;
  // Shade under the hood and round the lamp bay.
  o += `<path d="${CASE}" fill="none" stroke="#000" stroke-opacity="0.65" stroke-width="58" filter="url(#blur9)"/>`;
  o += '</g>';
  // Rolled outer edge: bright on the side of the light, dark on the other.
  o += `<path d="${PANEL}" fill="none" stroke="${lin('rim', ux(-2.0), uy(-1.0), ux(1.2), uy(1.0), [[0, '#E8EAEC', 0.55], [0.3, '#D0D2D6', 0.3], [0.65, '#808388', 0.12], [1, '#000', 0.4]])}" stroke-width="1.8"/>`;
  return o + '</g>';
}

/** Upright hairlines, each with its own length and strength, so that the band of light frays. */
function grain(light) {
  const r = rng(340034), x0 = ux(-2.33), x1 = ux(2.33); let o = '';
  for (let x = x0; x < x1; ) {
    const w = 0.5 + r() * 1.0, hi = r() < 0.52, a = hi ? 0.015 + r() ** 2.2 * 0.13 : 0.03 + r() ** 2 * 0.26;
    const y0 = uy(-1.14 + r() * 0.5 * (r() < 0.6 ? 0 : 1)), y1 = uy(1.09 - r() * 0.7 * (r() < 0.55 ? 0 : 1));
    o += `<rect x="${f(x)}" y="${f(y0)}" width="${f(w)}" height="${f(y1 - y0)}" fill="${hi ? '#FFFFFF' : '#000000'}" fill-opacity="${f(a)}"/>`;
    x += w * 0.8 + r() * 0.35;
  }
  // A few long soft streaks: the brush was wider than one hair.
  for (let i = 0; i < 60; i++) { const x = mix(x0, x1, r()), w = 3 + r() * 13; o += `<rect x="${f(x)}" y="${f(uy(-1.14))}" width="${f(w)}" height="${f(2.24 * R)}" fill="${r() < 0.5 ? '#FFFFFF' : '#000000'}" fill-opacity="${f(0.012 + r() * 0.035)}"/>`; }
  return o;
}

/** The lamp bay between the dials: black, as on the car. It holds the logo zone. */
function lampBay_board(st, pr) {
  const bay = P('M-0.70,-1.12 C-0.645,-0.975 -0.59,-0.872 -0.455,-0.867 L0.455,-0.867 C0.59,-0.872 0.645,-0.975 0.70,-1.12 C0.45,-1.155 -0.45,-1.155 -0.70,-1.12 Z');
  let o = '<g id="Z6 lamp bay and logo zone">';
  if (st.housing !== false) o += `<path d="${bay}" fill="${lin('bay', 0, uy(-1.14), 0, uy(-0.86), [[0, '#030304'], [0.6, '#09090B'], [1, '#101114']])}"/>`;
  // The bay's floor edge catches a little light; its upper part lies in the hood's shade.
  if (st.housing !== false) o += `<path d="${P('M-0.655,-0.985 C-0.60,-0.875 -0.56,-0.867 -0.455,-0.8645 L0.455,-0.8645 C0.56,-0.867 0.60,-0.875 0.655,-0.985')}" fill="none" stroke="${lin('bayrim', ux(-0.65), 0, ux(0.65), 0, [[0, '#FFFFFF', 0.05], [0.35, '#FFFFFF', 0.26], [1, '#FFFFFF', 0.05]])}" stroke-width="1.4"/>`;
  const cx = X(MID), cy = uy(-1.0), lv = pr.paper ? at('#D8DADD', STATIC) : at('#D8DADD', STATIC);
  const lg = st.logo || 'porsche';
  if (lg === 'porsche') {            // the shipped wordmark, assets/logos/svg/porsche.svg, 13.8 to 1
    const w = 196, k = w / 1800; o += `<g transform="translate(${f(cx - w / 2)} ${f(cy - (120 * k) / 2)}) scale(${k.toFixed(5)})" fill="${lv}">${PORSCHE}</g>`;
  } else o += T(cx, cy, lg, 22, { family: 'Saira', weight: 600, fill: lv, slant: 0, ls: 5 });
  return o + '</g>';
}
const PORSCHE = (() => { const s = fs.readFileSync(path.join(OUT, 'art', 'porsche.svg'), 'utf8'); const d = [...s.matchAll(/<path[^>]*\sd="([^"]+)"/g)].map((m) => m[1]); return `<g transform="scale(7.5)">${d.filter((q) => !/^M0 0h240/.test(q)).map((q) => `<path d="${q}"/>`).join('')}</g>`; })();

// ---------- the dials ----------
/** A plain hole in the metal: gloss black wall, its far side lit, its near side shading the face. */
function well_board(cx, cy, light, ticks, pr) {
  const key = LIGHT0 + light * 25, far = key + 180; let o = '';
  o += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${R}" fill="#020202"/>`;
  o += conic(cx, cy, R * (1 - D.wall / 2), R * D.wall, (a) => at('#9A9EA6', 0.0010 + 0.016 * lobe(a, far, 4) + 0.005 * lobe(a, far + 75, 14)));
  // The lit ticks stand mirrored in the wall, at 4 % of their light.
  for (const [a, w, c] of ticks) o += line(pt(cx, cy, 0.9705 * R, a), pt(cx, cy, 0.987 * R, a), w * 1.1, c, { op: f(0.03 + 0.1 * lobe(a, far, 2)) });
  // The metal's edge round the hole: a hairline, bright where the cut faces the key.
  o += conic(cx, cy, R + 0.5, 1.2, (a) => at('#D6D8DC', 0.006 + 0.2 * lobe(a, far, 3)));
  const rf = D.face * R;
  o += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${f(rf)}" fill="${pr.face}"/>`;
  const [sx, sy] = pt(cx, cy, rf * 0.35, far);
  o += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${f(rf)}" fill="${radg(`fshade${f(cx)}`, sx, sy, rf * 1.32, [[0, '#FFFFFF', pr.paper ? 0 : 0.028], [0.62, '#000', 0], [1, '#000', pr.paper ? 0.36 : 0.7]])}"/>`;
  return o;
}
/** Black pan heads with a cross, at 3 and 9 o'clock, 0.29 R out. */
function screws_board(cx, cy, light) {
  let o = ''; const key = LIGHT0 + light * 25;
  for (const [s, tw] of [[-1, 18], [1, 52]]) {
    const x = cx + s * 0.29 * R, y = cy, r = 0.0375 * R, [gx, gy] = pt(x, y, r * 0.45, key);
    o += `<circle cx="${f(x + 1)}" cy="${f(y + 1.6)}" r="${f(r + 1.2)}" fill="#000" fill-opacity="0.8"/>`;
    o += `<circle cx="${f(x)}" cy="${f(y)}" r="${f(r)}" fill="${radg(`scr${f(x)}`, gx, gy, r * 1.5, [[0, at('#C8CCD4', 0.075)], [0.4, '#1C1D20'], [1, '#060607']])}"/>`;
    for (const q of [tw, tw + 90]) o += line(pt(x, y, -r * 0.58, q), pt(x, y, r * 0.58, q), 2.2, '#000');
    const [hx, hy] = pt(x, y, r * 0.62, key); o += `<circle cx="${f(hx)}" cy="${f(hy)}" r="1.15" fill="#FFFFFF" fill-opacity="0.5"/>`;
  }
  return o;
}
const tick = (cx, cy, a, major, col, extra = {}) => line(pt(cx, cy, (major ? D.majIn : D.minIn) * R, a), pt(cx, cy, D.out * R, a), (major ? D.majW : D.minW) * R, col, extra);

/** Red light pipe in a black carrier, over a flat cap: bright at the tail, falling to the tip. */
function needle_board(cx, cy, a, pr, light, under = '') {
  const tail = -0.23 * R, tip = 0.85 * R, w0 = 0.047 * R, wm = 0.033 * R, w1 = 0.017 * R;
  const q = (r, w) => { const [x, y] = pt(cx, cy, r, a), n = [-Math.sin(rad(a)), Math.cos(rad(a))]; return [x + n[0] * w, y + n[1] * w]; };
  const poly = (e, t0, t1) => [q(t0, w0 / 2 + e), q(0.42 * R, wm / 2 + e), q(t1, w1 / 2 + e * 0.7), q(t1, -w1 / 2 - e * 0.7), q(0.42 * R, -wm / 2 - e), q(t0, -w0 / 2 - e)].map((p) => p.map(f).join(',')).join(' ');
  const off = pt(0, 0, 6.5, LIGHT0 + light * 25 + 180), n = pr.needle; let o = '<g>';
  o += `<polygon points="${poly(2, tail - 4, tip + 1)}" fill="#000" fill-opacity="${pr.paper ? 0.4 : 0.85}" transform="translate(${f(off[0])} ${f(off[1])})" filter="url(#blur3)"/>`;
  // Its own light on the face, warmest round the cap.
  if (!pr.paper) {
    o += `<polygon points="${poly(6, tail, tip)}" fill="${n}" fill-opacity="0.2" filter="url(#glow9)"/>`;
    for (const s of [0, 180]) o += arc(cx, cy, 0.138 * R, a + s - 34, a + s + 34, 3, '#FF6A24', { op: 0.5, filter: 'blur2' });
  }
  o += under;
  // The flat cap: satin black, a slow fall of light, its edge rounded.
  const rc = 0.13 * R, key = LIGHT0 + light * 25, [kx, ky] = pt(cx, cy, rc, key), [lx, ly] = pt(cx, cy, rc, key + 180);
  o += `<circle cx="${f(cx + off[0] * 0.5)}" cy="${f(cy + off[1] * 0.5)}" r="${f(rc + 1)}" fill="#000" fill-opacity="0.75" filter="url(#blur2)"/>`;
  o += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${f(rc)}" fill="${lin(`cap${f(cx)}`, kx, ky, lx, ly, [[0, '#26272B'], [0.5, '#141518'], [1, '#0A0A0C']])}"/>`;
  o += conic(cx, cy, rc - 1, 1.8, (g) => at('#C8CCD4', 0.004 + 0.075 * lobe(g, key, 4)), 72);
  // Carrier, then the bar.
  o += `<polygon points="${poly(1.7, tail - 4.5, tip + 1.5)}" fill="#050506"/>`;
  const g = lin(`bar${f(cx)}_${f(a)}`, ...pt(cx, cy, tail, a), ...pt(cx, cy, tip, a), [[0, blend(n, '#FFD0B8', 0.22)], [0.2, n], [0.3, dim(n, 0.86)], [0.62, dim(n, 0.66)], [1, dim(n, 0.6)]]);
  o += `<polygon points="${poly(0, tail, tip)}" fill="${g}"/>`;
  o += line(pt(cx, cy, tail + 3, a), pt(cx, cy, 0.3 * R, a), 1.6, '#FFFFFF', { op: 0.16 });
  return o + '</g>';
}

function tachometer(st, pr, light) {
  const cx = X(TX), cy = Y(AXIS), E = revEnd(st.limRpm), ang = (r) => revAngle(r, E), k = knee(E);
  const marks = [];
  for (let i = 0; i <= E; i++) {
    marks.push([i * 1000, true]);
    if (i < E) for (const j of i < k ? [500] : [200, 400, 600, 800]) marks.push([i * 1000 + j, false]);
  }
  const zone = (r) => r >= st.shiftRpm - 1 && r <= st.limRpm + 1, B = st.band;
  const redInk = at(C.red, 0.03), redLit = dim(C.red, 0.18 + 0.82 * B);
  const col = (r) => (zone(r) ? (B > 0 ? redLit : redInk) : pr.print);
  let o = '<g id="Z3 rev counter">';
  o += well(cx, cy, light, marks.map(([r, m]) => [ang(r), (m ? D.majW : D.minW) * R, col(r)]), pr);
  // The backlight round the lit red ticks.
  if (B > 0) for (const [r, m] of marks) if (zone(r)) o += tick(cx, cy, ang(r), m, redLit, { op: 0.75 * B, filter: 'glow5' });
  if (pr.glow) o += `<g filter="url(#glow5)" opacity="${pr.glow * 0.5}">${marks.filter(([r, m]) => m && !zone(r)).map(([r]) => tick(cx, cy, ang(r), true, pr.print)).join('')}</g>`;
  for (const [r, m] of marks) o += tick(cx, cy, ang(r), m, col(r));
  // Numerals: the car's own places on its scale of 10 (within 0.01 R), a clear seat on any other.
  const PHOTO = { 0: 0.754, 1: 0.752, 2: 0.733, 3: 0.733, 4: 0.75, 5: 0.735, 6: 0.732, 7: 0.732, 8: 0.75, 9: 0.754, 10: 0.728 };
  for (let i = 0; i <= E; i++) {
    const h = (i < k ? D.small : D.big) * (pr.paper ? 1.14 : 1), w = (String(i).length > 1 ? 1.3 : 0.86) * h, r = E === 10 ? PHOTO[i] - (pr.paper ? 0.012 : 0) : seat(ang(i * 1000), w, h) + 0.005;
    const [x, y] = pt(cx, cy, r * R, ang(i * 1000)); o += T(x, y, String(i), h * R, { family: NUM, weight: pr.paper ? 900 : 700, fill: pr.print });
  }
  o += T(cx + 0.011 * R, cy - 0.31 * R, 'x1000r/min', 0.083 * R, { family: 'Saira SemiCondensed', weight: 600, fill: pr.print });
  o += gearWindow(cx, cy, st, pr);
  o += screws(cx, cy, light);
  // The limiter's own mark: a frosted slot in the face, black until the limiter, white-hot on it.
  o += needle(cx, cy, ang(st.rpm), pr, light, limiterMark(cx, cy, ang(st.limRpm), st));
  return o + '</g>';
}
const revEnd = (lim) => clamp(Math.ceil(lim / 1000) + 1, 4, 20);

function limiterMark_board(cx, cy, a, st) {
  const p0 = pt(cx, cy, 0.818 * R, a), p1 = pt(cx, cy, 0.957 * R, a), w = 0.07 * R;
  const on = st.stage === 'limiter' && st.strobeOn;
  let o = line(p0, p1, w + 2.4, '#000');
  if (on) o += line(pt(cx, cy, 0.835 * R, a), pt(cx, cy, 0.94 * R, a), w - 2, '#FFFFFF', { op: 0.55, filter: 'blur2' });
  o += line(p0, p1, w, on ? C.hot : '#101114');
  return o;
}

/** The small dial of the car lies behind the big face, under a cut without a frame. */
function cutPath(cx, cy, roof, half, e = 0) {
  // roof: height of the flat top; pointed ends at (0.57, 0.655); the lower edge follows the dial.
  const px = (u) => f(cx + u * R), py = (v) => f(cy + v * R), r = 0.912 - e, tipx = 0.565 - e * 1.6, tipy = 0.655, ry = Math.sqrt(r * r - 0.44 * 0.44);
  return `M${px(-half + e)} ${py(roof + e)} L${px(half - e)} ${py(roof + e)} C${px(half + 0.05 - e)} ${py(roof + e)} ${px(half + 0.06)} ${py(roof + 0.05 + e)} ${px(half + 0.085)} ${py(roof + 0.09 + e)} L${px(tipx - 0.02)} ${py(tipy - 0.045)} C${px(tipx + 0.012)} ${py(tipy)} ${px(tipx - 0.004)} ${py(tipy + 0.035)} ${px(tipx - 0.03)} ${py(tipy + 0.06)} Q${px(0.5 - e)} ${py(tipy + 0.1)} ${px(0.44)} ${py(ry)} A${f(r * R)} ${f(r * R)} 0 0 1 ${px(-0.44)} ${py(ry)} Q${px(-0.5 + e)} ${py(tipy + 0.1)} ${px(-tipx + 0.03)} ${py(tipy + 0.06)} C${px(-tipx + 0.004)} ${py(tipy + 0.035)} ${px(-tipx - 0.012)} ${py(tipy)} ${px(-tipx + 0.02)} ${py(tipy - 0.045)} L${px(-half - 0.085)} ${py(roof + 0.09 + e)} C${px(-half - 0.06)} ${py(roof + 0.05 + e)} ${px(-half - 0.05 + e)} ${py(roof + e)} ${px(-half + e)} ${py(roof + e)} Z`;
}
function gearWindow_board(cx, cy, st, pr) {
  const roof = 0.275, half = 0.27, d = cutPath(cx, cy, roof, half); let o = '<g id="Z2 gear window">';
  const clip = def('gearclip', `<clipPath id="$ID"><path d="${d}"/></clipPath>`);
  // Black glass 3 px below the face: the face's edge shades its upper side, its lower lip is lit.
  o += `<path d="${d}" fill="${lin('gglass', 0, cy + roof * R, 0, cy + 0.92 * R, [[0, '#020203'], [0.35, pr.glass], [1, blend(pr.glass, '#26243A', 0.18)]])}"/>`;
  o += `<g clip-path="${clip}"><path d="${d}" transform="translate(0 5)" fill="none" stroke="#000" stroke-width="12" filter="url(#blur3)"/>`;
  o += `<path d="${d}" transform="translate(0 -1.4)" fill="none" stroke="${lin('glip', 0, cy + 0.6 * R, 0, cy + 0.92 * R, [[0, '#FFFFFF', 0], [1, '#FFFFFF', 0.3]])}" stroke-width="2.6"/></g>`;
  o += `<path d="${d}" fill="none" stroke="#000" stroke-width="1.6"/>`;
  // The gear's steady signs: an amber frame at the shift; on the limiter a red bow under the gear
  // (Lead · Design, R0 2026-12-22: 185 px from the dial's middle, 74 degrees, 14 px, round ends).
  const rim = cutPath(cx, cy, roof, half, 0.014);
  if (st.stage === 'shift') o += `<path d="${rim}" fill="none" stroke="${C.amber}" stroke-opacity="0.6" stroke-width="8" filter="url(#glow5)"/><path d="${rim}" fill="none" stroke="${C.amber}" stroke-width="6"/>`;
  if (st.stage === 'limiter') {
    const q0 = pt(cx, cy, 185, 90 + 37), q1 = pt(cx, cy, 185, 90 - 37), bow = `M${f(q0[0])} ${f(q0[1])} A185 185 0 0 0 ${f(q1[0])} ${f(q1[1])}`;
    o += `<path d="${bow}" fill="none" stroke="#FF3B30" stroke-opacity="0.35" stroke-width="14" stroke-linecap="round" filter="url(#glow5)"/><path d="${bow}" fill="none" stroke="#FF3B30" stroke-width="14" stroke-linecap="round"/>`;
  }
  const two = st.gear.length > 1; o += T(cx, cy + 0.585 * R, st.gear, two ? 88 : 108, { family: 'Saira Condensed', weight: 800, fill: pr.lcd });
  return o + '</g>';
}

function speedometer(st, pr, light) {
  const cx = X(SX), cy = Y(AXIS), end = st.speedEnd, ang = (v) => mphAngle(v, end), marks = [];
  for (let v = 0; v <= end; v += 10) marks.push([v, v % 20 === 0]);
  let o = '<g id="Z4 speedometer">';
  o += well(cx, cy, light, marks.map(([v, m]) => [ang(v), (m ? 0.037 : 0.031) * R, pr.print]), pr);
  const tk = (v, m, x = {}) => line(pt(cx, cy, (m ? D.majIn : 0.845) * R, ang(v)), pt(cx, cy, D.out * R, ang(v)), (m ? 0.038 : 0.03) * R, pr.print, x);
  if (pr.glow) o += `<g filter="url(#glow5)" opacity="${pr.glow * 0.5}">${marks.filter((m) => m[1]).map(([v]) => tk(v, true)).join('')}</g>`;
  for (const [v, m] of marks) o += tk(v, m);
  const h = 0.134, W = { 1: 0.11, 2: 0.222, 3: 0.284 };
  for (const [v, m] of marks) if (m) { const a = ang(v), s = String(v), r = seat(a, W[s.length], h) + (v === 0 ? 0.02 : 0.004), [x, y] = pt(cx, cy, r * R, a); o += T(x, y, s, h * R, { family: NUM, weight: pr.paper ? 900 : 700, fill: pr.print }); }
  // The UK car's second scale: small km/h figures inside, at the level of fine print.
  if (st.inner !== false) for (let k = 0; k <= 320; k += 20) {
    const mph = k / 1.609344; if (mph > end) break; const a = ang(mph), [x, y] = pt(cx, cy, 0.428 * R, a);
    o += line(pt(cx, cy, 0.497 * R, a), pt(cx, cy, 0.522 * R, a), 2, pr.fine);
    if (k % 40 === 0) o += T(x, y, String(k), 0.055 * R, { family: 'Saira SemiCondensed', weight: 600, fill: pr.fine });
  }
  o += T(cx, cy - 0.318 * R, 'MPH', 0.09 * R, { family: 'Saira SemiCondensed', weight: 700, fill: pr.print });
  o += T(cx, cy - 0.21 * R, 'km/h', 0.058 * R, { family: 'Saira SemiCondensed', weight: 600, fill: pr.fine });
  o += odometer(cx, cy, st, pr, light);
  o += screws(cx, cy, light);
  o += needle(cx, cy, ang(st.mph), pr, light);
  return o + '</g>';
}
/** The odometer's window with its pointed frame, the only frame on a face. It shows the speed. */
function odometer_board(cx, cy, st, pr, light) {
  const px = (u) => f(cx + u * R), py = (v) => f(cy + v * R);
  const lens = (e) => { const r = 0.925 - e, ry = Math.sqrt(r * r - 0.42 * 0.42); return `M${px(-0.385 + e * 0.6)} ${py(0.475 + e)} L${px(0.385 - e * 0.6)} ${py(0.475 + e)} C${px(0.43 - e * 0.6)} ${py(0.475 + e)} ${px(0.45 - e * 0.6)} ${py(0.5 + e)} ${px(0.468 - e * 0.6)} ${py(0.53 + e)} L${px(0.572 - e * 1.7)} ${py(0.665)} C${px(0.585 - e * 1.7)} ${py(0.695)} ${px(0.57 - e * 1.7)} ${py(0.72)} ${px(0.545 - e * 1.5)} ${py(0.745 - e * 0.3)} Q${px(0.49 - e)} ${py(0.795 - e * 0.6)} ${px(0.42)} ${py(ry)} A${f(r * R)} ${f(r * R)} 0 0 1 ${px(-0.42)} ${py(ry)} Q${px(-0.49 + e)} ${py(0.795 - e * 0.6)} ${px(-0.545 + e * 1.5)} ${py(0.745 - e * 0.3)} C${px(-0.57 + e * 1.7)} ${py(0.72)} ${px(-0.585 + e * 1.7)} ${py(0.695)} ${px(-0.572 + e * 1.7)} ${py(0.665)} L${px(-0.468 + e * 0.6)} ${py(0.53 + e)} C${px(-0.45 + e * 0.6)} ${py(0.5 + e)} ${px(-0.43 + e * 0.6)} ${py(0.475 + e)} ${px(-0.385 + e * 0.6)} ${py(0.475 + e)} Z`; };
  let o = '';
  o += `<path d="${lens(0)}" transform="translate(2.5 4)" fill="#000" fill-opacity="0.8" filter="url(#blur3)"/>`;
  o += `<path d="${lens(0)}" fill="${lin('odo', 0, cy + 0.47 * R, 0, cy + 0.93 * R, [[0, '#1B1C1F'], [0.25, '#0E0E10'], [1, '#08080A']])}"/>`;
  o += `<path d="${lens(0.005)}" fill="none" stroke="${lin('odorim', 0, cy + 0.47 * R, 0, cy + 0.8 * R, [[0, '#FFFFFF', 0.34], [0.35, '#FFFFFF', 0.1], [1, '#FFFFFF', 0.04]])}" stroke-width="1.7"/>`;
  o += `<path d="${lens(0.035)}" fill="none" stroke="#000" stroke-width="2.4"/><path d="${lens(0.042)}" fill="none" stroke="#FFFFFF" stroke-opacity="0.07" stroke-width="1.2"/>`;
  const w = 0.80 * R, h = 0.285 * R, x = cx - w / 2, y = cy + 0.53 * R;
  o += `<rect x="${f(x - 2)}" y="${f(y - 2)}" width="${f(w + 4)}" height="${f(h + 4)}" rx="4" fill="#000"/>`;
  if (st.lcd === 'positive') {        // the car's own pale window with dark figures
    o += `<rect x="${f(x)}" y="${f(y)}" width="${f(w)}" height="${f(h)}" rx="3" fill="${at('#CFC8E8', 0.42)}"/>`;
    o += T(cx, y + h / 2, String(st.mph), 44, { family: 'Saira Condensed', weight: 800, fill: '#0A0912' });
  } else {
    o += `<rect x="${f(x)}" y="${f(y)}" width="${f(w)}" height="${f(h)}" rx="3" fill="${lin('odoglass', 0, y, 0, y + h, [[0, pr.glass], [1, blend(pr.glass, '#26243A', 0.25)]])}"/>`;
    o += T(cx, y + h / 2, String(st.mph), 45, { family: 'Saira Condensed', weight: 800, fill: pr.lcd });
  }
  o += `<rect x="${f(x)}" y="${f(y)}" width="${f(w)}" height="6" fill="${lin('odosh', 0, y, 0, y + 6, [[0, '#000', 0.8], [1, '#000', 0]])}"/>`;
  return o;
}

/** One clear cover spans panel and dials: one soft streak, drawn under everything that is live. */
function coverStreak_board(light) {
  const s = light * 0.25, d = P(`M${(-2.26 + s * 0).toFixed(3)},-0.42 C-1.5,-0.86 -0.7,-0.80 0,-0.72 C0.75,-0.64 1.5,-0.70 2.24,-0.50 L2.27,-0.30 C1.5,-0.52 0.75,-0.50 0,-0.585 C-0.7,-0.66 -1.5,-0.70 -2.29,-0.20 Z`);
  const g = lin('streak', ux(-2.3), 0, ux(2.3), 0, [[0, '#FFFFFF', 0], [clamp(0.22 + s, 0.05, 0.9), '#E8EEFF', 0.085], [clamp(0.5 + s, 0.1, 0.95), '#E8EEFF', 0.05], [clamp(0.75 + s, 0.15, 0.97), '#E8EEFF', 0.07], [1, '#FFFFFF', 0]]);
  return `<path id="cover streak" d="${d}" fill="${g}" filter="url(#blur3)"/>`;
}

// ---------- the Multi Function Display ----------
const M = { x: -720, y: -180, w: 452, h: 266, cowl: 8, top: 14 };
const FA = { x: M.x + M.cowl, y: M.y + M.top, w: M.w - 2 * M.cowl, h: M.h - M.top };   // the fascia
const SC = { x: FA.x + 24, y: FA.y + 26, w: 308, h: 180 };                              // 400 : 234
const STRIP = { cx: FA.x + FA.w - 46, rev: FA.y + 38, lamp: FA.y + 62, push: FA.y + 98, joy: FA.y + 162, r: 36 };
const LEDGE = SC.y + SC.h + 9;

function mfd_board(st, pr, light) {
  const rr = (x, y, w, h, r) => `M${f(X(x) + r)} ${f(Y(y))} H${f(X(x) + w - r)} Q${f(X(x) + w)} ${f(Y(y))} ${f(X(x) + w)} ${f(Y(y) + r)} V${f(Y(y) + h - r)} Q${f(X(x) + w)} ${f(Y(y) + h)} ${f(X(x) + w - r)} ${f(Y(y) + h)} H${f(X(x) + r)} Q${f(X(x))} ${f(Y(y) + h)} ${f(X(x))} ${f(Y(y) + h - r)} V${f(Y(y) + r)} Q${f(X(x))} ${f(Y(y))} ${f(X(x) + r)} ${f(Y(y))} Z`;
  const bow = (x, y, w, h, r, b) => `M${f(X(x))} ${f(Y(y) + h - 14)} V${f(Y(y) + r)} Q${f(X(x))} ${f(Y(y) + b)} ${f(X(x) + r)} ${f(Y(y) + b * 0.72)} Q${f(X(x) + w / 2)} ${f(Y(y) - b * 0.5)} ${f(X(x) + w - r)} ${f(Y(y) + b * 0.72)} Q${f(X(x) + w)} ${f(Y(y) + b)} ${f(X(x) + w)} ${f(Y(y) + r)} V${f(Y(y) + h - 14)} Q${f(X(x) + w)} ${f(Y(y) + h)} ${f(X(x) + w - 16)} ${f(Y(y) + h)} H${f(X(x) + 16)} Q${f(X(x))} ${f(Y(y) + h)} ${f(X(x))} ${f(Y(y) + h - 14)} Z`;
  const x0 = X(M.x), y0 = Y(M.y), sh = light * 0.3; let o = '<g id="Z5 MFD">';
  // Housing off in the OSD: the glass and the REV. lamp stay, the housing with its keys goes.
  if (st.housing === false) return o + screen(st, pr) + T(X(STRIP.cx) + 1, Y(STRIP.rev), 'REV.', 11, { family: 'Saira SemiCondensed', weight: 600, fill: C.legend, slant: 0 }) + revLamp(st, X(STRIP.cx) + 3, Y(STRIP.lamp), 11) + '</g>';
  // The cowl over it: the car's hood, which shades the fascia's upper edge.
  o += `<path d="${bow(M.x, M.y, M.w, M.h, 44, 9)}" fill="${lin('cowl', 0, y0, 0, y0 + M.h, [[0, '#26282C'], [0.08, '#141518'], [0.5, '#0C0C0E'], [1, '#08080A']])}"/>`;
  o += `<path d="${bow(M.x + 1, M.y + 1, M.w - 2, M.h - 2, 43, 9)}" fill="none" stroke="${lin('cowlrim', 0, y0, 0, y0 + 70, [[0, '#FFFFFF', 0.24], [1, '#FFFFFF', 0]])}" stroke-width="1.6"/>`;
  // The fascia: matt charcoal, no pattern.
  const fx = X(FA.x), fy = Y(FA.y), fas = bow(FA.x, FA.y, FA.w, FA.h - 4, 36, 7);
  o += `<path d="${fas}" fill="${lin('fascia', fx, fy, fx + FA.w * 0.25, fy + FA.h, [[0, '#101114'], [0.1, '#1B1D20'], [0.45, '#191A1E'], [0.84, '#131417'], [1, '#0E0F11']])}"/>`;
  const clip = def('fasclip', `<clipPath id="$ID"><path d="${fas}"/></clipPath>`);
  o += `<g clip-path="${clip}"><rect x="${f(fx)}" y="${f(fy)}" width="${FA.w}" height="${FA.h}" fill="${radg('faslight', fx + FA.w * (0.62 + sh), fy + FA.h * 0.12, FA.w * 0.6, [[0, '#C4CCD8', 0.085], [1, '#C4CCD8', 0]])}"/>`;
  o += `<path d="${fas}" fill="none" stroke="#000" stroke-width="18" stroke-opacity="0.75" filter="url(#blur6)" transform="translate(0 2)"/></g>`;
  // The ledge that leans forward and carries the keys.
  const ly = Y(LEDGE), lb = fy + FA.h - 4;
  o += `<g clip-path="${clip}"><rect x="${f(fx)}" y="${f(ly)}" width="${FA.w}" height="${f(lb - ly)}" fill="${lin('ledge', 0, ly, 0, lb, [[0, '#26282C'], [0.18, '#1D1F23'], [0.8, '#121316'], [1, '#08080A']])}"/><rect x="${f(fx)}" y="${f(ly - 1)}" width="${FA.w}" height="1.8" fill="${lin('ledgec', fx, 0, fx + FA.w, 0, [[0, '#FFFFFF', 0.04], [clamp(0.45 + sh, 0.1, 0.9), '#FFFFFF', 0.22], [1, '#FFFFFF', 0.05]])}"/></g>`;
  // The sloped recess: top wall in shade, lower and right walls lit.
  const s = 11, a = [X(SC.x), Y(SC.y)], w = SC.w, h = SC.h;
  o += `<path d="${rr(SC.x - s, SC.y - s, w + 2 * s, h + s + 7, 11)}" fill="#050506" stroke="#000" stroke-width="2"/>`;
  const quad = (p, c) => `<polygon points="${p.map((q) => q.map(f).join(',')).join(' ')}" fill="${c}"/>`;
  const ox = a[0] - s + 1, oy = a[1] - s + 1, ox1 = a[0] + w + s - 1, oy1 = a[1] + h + 6, ix1 = a[0] + w, iy1 = a[1] + h;
  o += quad([[ox + 7, oy], [ox1 - 7, oy], [ix1, a[1]], [a[0], a[1]]], lin('wt', 0, oy, 0, a[1], [[0, '#101114'], [1, '#030304']]));
  o += quad([[ox, oy + 7], [a[0], a[1]], [a[0], iy1], [ox, oy1 - 5]], lin('wl', ox, 0, a[0], 0, [[0, '#141518'], [1, '#070708']]));
  o += quad([[ox1, oy + 7], [ix1, a[1]], [ix1, iy1], [ox1, oy1 - 5]], lin('wr', ix1, 0, ox1, 0, [[0, '#16181B'], [1, at('#AEB6C2', 0.034)]]));
  o += quad([[ox + 5, oy1], [ox1 - 5, oy1], [ix1, iy1], [a[0], iy1]], lin('wb', 0, iy1, 0, oy1, [[0, '#1A1C1F'], [1, at('#AEB6C2', 0.042)]]));
  o += screen(st, pr);
  // One faint slanted reflection on the glass, clear of the figures' column.
  o += `<polygon points="${f(a[0] + 14)},${f(a[1])} ${f(a[0] + 74)},${f(a[1])} ${f(a[0] + 22)},${f(iy1)} ${f(a[0])},${f(iy1)} ${f(a[0])},${f(a[1] + 58)}" fill="#FFFFFF" fill-opacity="0.018"/>`;
  // Right strip: REV. lamp, TV, PUSH ENTER/RESET, joystick, each where the photo has it.
  const cx = X(STRIP.cx), leg = { family: 'Saira SemiCondensed', weight: 600, fill: C.legend, slant: 0 };
  o += T(cx + 1, Y(STRIP.rev), 'REV.', 11, leg);
  o += revLamp(st, cx + 3, Y(STRIP.lamp), 11);
  const tx = cx - 34, ty = Y(STRIP.push) + 4;
  o += `<circle cx="${f(tx)}" cy="${f(ty)}" r="11.5" fill="#050506"/><circle cx="${f(tx)}" cy="${f(ty)}" r="9.8" fill="${radg('tv', tx - 3, ty - 4, 13, [[0, '#2A2C30'], [1, '#0C0C0E']])}"/>` + T(tx, ty, 'TV', 7, leg);
  o += T(cx + 13, Y(STRIP.push) - 6, 'PUSH', 8, { ...leg, family: 'Saira Condensed' }) + T(cx + 13, Y(STRIP.push) + 7, 'ENTER/RESET', 8, { ...leg, family: 'Saira Condensed' });
  o += joystick(cx, Y(STRIP.joy), STRIP.r, light);
  // Two joined pairs of flat keys, a slim light between them: 0.44 of the housing's width on both photos.
  const kw = 44, kh = 22, kx = X(SC.x) + 95, ky = ly + 8, lab = ['DISP', 'RETURN', 'MENU', 'MODE'];
  o += `<rect x="${f(kx - 3)}" y="${f(ky - 2.5)}" width="${4 * kw + 21}" height="${kh + 5}" rx="4" fill="#020202"/>`;
  lab.forEach((q, i) => {
    const bx = kx + i * (kw + 1) + (i > 1 ? 12 : 0), l = i % 2 === 0;
    o += `<path d="M${f(bx + (i === 0 ? 5 : 0))} ${f(ky)} H${f(bx + kw - (i === 3 ? 5 : 0))} L${f(bx + kw)} ${f(ky + kh)} H${f(bx)} Z" fill="${lin(`key${i}`, 0, ky, 0, ky + kh, [[0, '#33363B'], [0.12, '#212327'], [0.85, '#17181B'], [1, '#0E0F11']])}"/>`;
    o += T(bx + kw / 2, ky + kh / 2 + 0.5, q, 7.5, { ...leg, weight: 600 });
  });
  o += `<rect x="${f(kx + 2 * kw + 4)}" y="${f(ky + 1)}" width="7" height="${kh - 2}" rx="2" fill="${lin('sens', 0, ky, 0, ky + kh, [[0, '#4A4E55'], [0.3, '#1A1B1E'], [1, '#101114']])}"/>`;
  return o + '</g>';
}
/** The R34's own shift lamp, a smoked red lens in a black seat: dark, or steady red. */
function revLamp(st, x, y, r) {
  const lit = st.stage === 'shift' || st.stage === 'limiter'; let o = '';
  o += `<circle cx="${f(x)}" cy="${f(y)}" r="${r + 5}" fill="${lin('seat', 0, y - r - 5, 0, y + r + 5, [[0, '#050506'], [1, '#2B2D31']])}"/><circle cx="${f(x)}" cy="${f(y)}" r="${r + 3}" fill="#040405"/>`;
  if (lit) o += `<circle cx="${f(x)}" cy="${f(y)}" r="${r * 2.1}" fill="${C.warning}" fill-opacity="0.34" filter="url(#glow5)"/><circle cx="${f(x)}" cy="${f(y)}" r="${r}" fill="${radg('lamplit', x - 2, y - 2, r * 1.25, [[0, '#FFD9CE'], [0.3, '#FF5440'], [0.75, '#F02430'], [1, '#A80E1A']])}"/>`;
  else o += `<circle cx="${f(x)}" cy="${f(y)}" r="${r}" fill="${radg('lampoff', x - 3, y - 4, r * 1.3, [[0, '#4A161A'], [0.5, '#25080B'], [1, '#0D0304']])}"/><ellipse cx="${f(x - 3.4)}" cy="${f(y - 4.4)}" rx="3" ry="1.9" fill="#FFFFFF" fill-opacity="0.2" transform="rotate(-38 ${f(x - 3.4)} ${f(y - 4.4)})"/>`;
  return o;
}
/** A smooth, dished silver ring with four black slots; a black cup with a raised button. */
function joystick(x, y, r, light) {
  const key = LIGHT0 + light * 25; let o = `<circle cx="${f(x + 1.5)}" cy="${f(y + 3)}" r="${r + 4}" fill="#000" fill-opacity="0.75" filter="url(#blur3)"/><circle cx="${f(x)}" cy="${f(y)}" r="${r + 2}" fill="#060607"/>`;
  const ri = r * 0.58, ro = r, n = 8;       // the band is 0.42 of the radius, dished: lit outside at the key, inside on the far side
  for (let i = 0; i < n; i++) { const t = (i + 0.5) / n, rr = mix(ri, ro, t); o += conic(x, y, rr, (ro - ri) / n + 0.6, (a) => at('#C9CACC', clamp(0.028 + 0.15 * (t * lobe(a, key, 1.6) + (1 - t) * 0.8 * lobe(a, key + 180, 1.6)) + 0.05 * Math.exp(-(((t - 0.52) / 0.2) ** 2)), 0, 0.2)), 60); }
  for (const a of [-90, 0, 90, 180]) o += line(pt(x, y, r * 0.8, a), pt(x, y, r * 0.97, a), 3, '#050506');
  o += `<circle cx="${f(x)}" cy="${f(y)}" r="${f(ri)}" fill="${lin('jcup', 0, y - ri, 0, y + ri, [[0, '#020203'], [1, '#1C1D20']])}"/>`;
  o += `<circle cx="${f(x)}" cy="${f(y)}" r="${f(ri * 0.62)}" fill="#030304"/><circle cx="${f(x)}" cy="${f(y)}" r="${f(ri * 0.55)}" fill="${radg('jbtn', x - 3, y - 5, ri * 0.8, [[0, '#3A3D42'], [0.6, '#1A1B1E'], [1, '#0E0F11']])}"/>`;
  return o;
}

// ---------- the pages of the display ----------
const BMIN = -0.5, BMAX = 1.2, bf = (v) => clamp((v - BMIN) / (BMAX - BMIN), 0, 1);
function screen(st, pr) {
  const x = X(SC.x), y = Y(SC.y); let o = `<rect x="${f(x)}" y="${f(y)}" width="${SC.w}" height="${SC.h}" fill="${lin('scr', x, y, x + 60, y + SC.h, [[0, '#090A14'], [1, '#04050A']])}"/>`;
  return o + (st.page === 'history' ? historyPage(st, pr) : st.page === 'g' ? gPage(st) : barPage(st, pr));
}
/** The car's bar page: a ruled row for each value, name | bar | figure. */
// The bars' green: in the glance view no brighter than the rev counter's print (sign-off F5).
const BAR = 0.28;
function barPage(st, pr) {
  const x0 = X(SC.x), y0 = Y(SC.y), rows = [
    { cap: 'BOOST', frac: bf(st.boost), zero: bf(0), mark: bf(st.redBoost), txt: st.boost.toFixed(2), unit: 'bar' },
    { cap: 'THROTTLE', frac: st.throttle / 100, zero: 0, mark: null, txt: String(Math.round(st.throttle)), unit: '%' },
    { cap: 'TORQUE', frac: st.torque / 100, zero: 0, mark: st.redTorque < 100 ? st.redTorque / 100 : null, txt: String(Math.round(st.torque)), unit: '%' }];
  const pad = 6, gap = 5, rh = (SC.h - 2 * pad - 2 * gap) / 3, c1 = 108, c2 = 210, L = x0 + pad, W = SC.w - 2 * pad; let o = '';
  rows.forEach((r, k) => {
    const y = y0 + pad + k * (rh + gap), cy = y + rh / 2, over = r.mark != null && r.frac > r.mark;
    if (over) o += `<rect x="${f(L)}" y="${f(y)}" width="${c1 - pad}" height="${f(rh)}" fill="${at('#E8EAF0', 0.32)}"/>`;
    o += `<rect x="${f(L)}" y="${f(y)}" width="${f(W)}" height="${f(rh)}" fill="none" stroke="${C.hair}" stroke-width="2"/>`;
    for (const c of [c1, c2]) o += `<rect x="${f(x0 + c - 1)}" y="${f(y)}" width="2" height="${f(rh)}" fill="${C.hair}"/>`;
    o += T(L + 7, cy - 6, r.cap, 14, { fill: over ? '#05060B' : at('#C2C8D6', 0.3), anchor: 'start', family: 'Saira SemiCondensed' });
    const b0 = x0 + c1 + 5, b1 = x0 + c2 - 5, bx = (v) => mix(b0, b1, clamp(v, 0, 1)), by = y + rh * 0.2, bh = rh * 0.6, m = r.mark ?? 2, lo = Math.min(r.zero, r.frac), hi = Math.max(r.zero, r.frac);
    if (Math.min(hi, m) > lo) o += `<rect x="${f(bx(lo))}" y="${f(by)}" width="${f(bx(Math.min(hi, m)) - bx(lo))}" height="${f(bh)}" fill="${dim(C.go, BAR)}"/>`;
    if (hi > m) o += `<rect x="${f(bx(Math.max(m, lo)))}" y="${f(by)}" width="${f(bx(hi) - bx(Math.max(m, lo)))}" height="${f(bh)}" fill="${C.warning}"/>`;
    if (r.zero > 0) o += `<rect x="${f(bx(r.zero) - 1)}" y="${f(by - 5)}" width="2" height="${f(bh + 10)}" fill="${C.hair}"/>`;
    if (r.mark != null) o += `<rect x="${f(bx(r.mark) - 1)}" y="${f(by - 5)}" width="2" height="${f(bh + 10)}" fill="${dim(C.warning, 0.6)}"/>`;
    if (st.peaks && st.peaks[k] > r.frac + 0.02) o += `<rect x="${f(bx(st.peaks[k]) - 1.5)}" y="${f(by - 3)}" width="3" height="${f(bh + 6)}" fill="${dim(C.ink, 0.8)}"/>`;
    const vx = x0 + SC.w - 11;
    o += T(vx, cy, r.txt, 28, { family: 'Saira Condensed', weight: 700, fill: over ? '#FFB4AB' : pr.lcd, anchor: 'end' });
    if (over) { const tx = x0 + c2 + 4; o += `<path d="M${f(tx)} ${f(cy + 9)} L${f(tx + 7)} ${f(cy - 9)} L${f(tx + 14)} ${f(cy + 9)} Z" fill="${C.warning}"/>`; }
    o += T(L + 7, cy + 13, r.unit, 10, { family: 'Saira SemiCondensed', weight: 600, fill: over ? '#05060B' : C.legend, anchor: 'start' });
  });
  return o;
}
function historyPage(st, pr) {
  const x0 = X(SC.x), y0 = Y(SC.y), gx0 = x0 + 38, gx1 = x0 + 172, gy0 = y0 + 26, gy1 = y0 + SC.h - 28; let o = '';
  for (let i = 0; i <= 6; i++) o += `<rect x="${f(gx0)}" y="${f(mix(gy0, gy1, i / 6))}" width="${f(gx1 - gx0)}" height="1" fill="${C.hairDim}"/>`;
  for (let i = 0; i <= 3; i++) o += `<rect x="${f(mix(gx0, gx1, i / 3))}" y="${f(gy0)}" width="1" height="${f(gy1 - gy0)}" fill="${C.hairDim}"/>`;
  o += `<rect x="${f(gx0)}" y="${f(gy0)}" width="${f(gx1 - gx0)}" height="${f(gy1 - gy0)}" fill="none" stroke="${C.hair}" stroke-width="2"/>`;
  const yv = (v) => gy1 - (gy1 - gy0) * bf(v), N = 90, pts = [];
  for (let i = 0; i < N; i++) { const t = i / (N - 1); let v = -0.3 + 0.15 * Math.sin(t * 9); if (t > 0.35) v = -0.2 + (t - 0.35) * 3.2; if (t > 0.6 && t < 0.64) v = 0.3; if (t > 0.64) v = 0.35 + (t - 0.64) * 2.4; v = Math.min(v, st.histPeak ?? 1.12); pts.push([mix(gx0, gx1, t), yv(v), v]); }
  const ym = yv(st.redBoost); let sh = '';
  for (let i = 1; i < N; i++) if (pts[i][2] > st.redBoost) sh += `M${f(pts[i - 1][0])} ${f(ym)} L${f(pts[i - 1][0])} ${f(Math.min(pts[i - 1][1], ym))} L${f(pts[i][0])} ${f(pts[i][1])} L${f(pts[i][0])} ${f(ym)} Z `;
  if (sh) o += `<path d="${sh}" fill="${C.warning}" fill-opacity="0.35"/>`;
  o += `<line x1="${f(gx0)}" y1="${f(ym)}" x2="${f(gx1)}" y2="${f(ym)}" stroke="${dim(C.warning, 0.5)}" stroke-width="1.5" stroke-dasharray="5 4"/>`;
  o += `<polyline points="${pts.map((p) => `${f(p[0])},${f(p[1])}`).join(' ')}" fill="none" stroke="${dim(C.go, 0.75)}" stroke-width="3" stroke-linejoin="round"/>`;
  const tx = { weight: 600, fill: C.legend };
  for (const v of [1, 0.5, 0, -0.5]) o += T(gx0 - 6, yv(v), v === 0 ? '0' : v.toFixed(1), 11, { ...tx, anchor: 'end' });
  ['30', '20', '10', '0'].forEach((l, i) => { o += T(mix(gx0, gx1, i / 3), gy1 + 14, l, 11, tx); });
  o += T(x0 + 8, y0 + 13, 'BOOST x100kPa', 11, { ...tx, weight: 700, anchor: 'start' });
  return o + ftorque(st, x0 + 240, y0 + 112);
}
const FT = [[0, 0], [2, 28], [4, 71], [6, 105], [8, 131], [10, 154], [15, 174], [20, 197], [25, 219], [30, 237], [40, 255], [50, 272]];
const ftA = (v) => { v = clamp(v, 0, 50); for (let i = 1; i < FT.length; i++) if (v <= FT[i][0]) { const [a0, d0] = FT[i - 1], [a1, d1] = FT[i]; return 90 + d0 + ((d1 - d0) * (v - a0)) / (a1 - a0); } return 362; };
function ftorque(st, cx, cy) {
  const r = 46, tx = { weight: 600, fill: C.legend }; let o = arc(cx, cy, r - 7, ftA(0), ftA(50), 13, at('#8A8A88', 0.06));
  for (const [v] of FT) o += line(pt(cx, cy, r - 13, ftA(v)), pt(cx, cy, r, ftA(v)), 2.4, v >= 40 ? dim(C.warning, 0.55) : C.hair);
  for (const v of [0, 4, 10, 20, 40]) { const [x, y] = pt(cx, cy, r + 11, ftA(v)); o += T(x, y, String(v), 10, tx); }
  o += `<path d="M${f(cx)} ${f(cy)} L${f(cx + r + 2)} ${f(cy)} A${r + 2} ${r + 2} 0 0 1 ${f(cx)} ${f(cy + r + 2)} Z" fill="${lin('peak', cx, cy, cx + r, cy + r, [[0, at('#157A84', 0.1)], [1, '#0C4067']])}"/>`;
  if (st.ftPeak > 0) o += line([cx, cy], pt(cx, cy, r - 4, ftA(st.ftPeak)), 2.4, C.ink);
  o += line([cx, cy], pt(cx, cy, r - 4, ftA(st.ft)), 3.4, '#F0806C') + `<circle cx="${f(cx)}" cy="${f(cy)}" r="7.5" fill="${at('#8A8A88', 0.14)}"/>`;
  o += T(cx + 27, cy + 20, st.ftPeak.toFixed(1), 18, { family: 'Saira Condensed' }) + T(cx + 26, cy + 37, 'PEAK', 8, { weight: 700 });
  o += T(cx - 58, cy - 99, 'F-TORQUE x10N·m', 10, { ...tx, weight: 700, anchor: 'start', family: 'Saira SemiCondensed' }) + T(cx - 58, cy - 82, 'MODEL', 10, { ...tx, weight: 700, anchor: 'start', family: 'Saira SemiCondensed' });
  return o;
}
function gPage(st) {
  const cx = X(SC.x + SC.w / 2), cy = Y(SC.y + SC.h / 2), r = 72, over = Math.hypot(st.gLat, st.gLong) > 1; let o = '';
  o += `<rect x="${f(cx - r - 10)}" y="${f(cy - 0.5)}" width="${2 * r + 20}" height="1" fill="${C.hairDim}"/><rect x="${f(cx - 0.5)}" y="${f(cy - r - 10)}" width="1" height="${2 * r + 20}" fill="${C.hairDim}"/>`;
  o += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${r / 2}" fill="none" stroke="${C.hairDim}" stroke-width="1.5"/><circle cx="${f(cx)}" cy="${f(cy)}" r="${r}" fill="none" stroke="${over ? C.warning : C.hair}" stroke-width="2"/>`;
  o += `<circle cx="${f(cx + st.gLat * r)}" cy="${f(cy - st.gLong * r)}" r="9" fill="${C.amber}"/>`;
  o += T(X(SC.x + 12), Y(SC.y + 18), 'G', 15, { fill: C.legend, anchor: 'start' }) + T(X(SC.x + SC.w - 26), Y(SC.y + SC.h - 22), Math.hypot(st.gLat, st.gLong).toFixed(2), 23, { family: 'Saira Condensed', anchor: 'end' }) + T(X(SC.x + SC.w - 10), Y(SC.y + SC.h - 18), 'g', 12, { weight: 600, fill: C.legend, anchor: 'end' });
  return o;
}

// ---------- the boards ----------
const blur = (id, s, m = 60) => `<filter id="${id}" x="-${m}%" y="-${m}%" width="${100 + 2 * m}%" height="${100 + 2 * m}%"><feGaussianBlur stdDeviation="${s}"/></filter>`;
const FILTERS = blur('blur2', 1.6) + blur('blur3', 3) + blur('blur6', 6) + blur('blur9', 12, 20) + blur('glow5', 4.5, 120) + blur('glow9', 9, 120);
function board(st, preset = 'StockNight') {
  defs = []; ids = new Set(); const pr = PRESETS[preset], light = st.light ?? 0;
  const body = (st.housing === false ? '' : binnacle(light)) + lampBay(st, pr) + mfd(st, pr, light) + dials(st, pr, light);
  return `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><defs>${FILTERS}${defs.join('')}</defs><rect width="3840" height="2160" fill="#000000"/>${body}</svg>`;
}
// The streak lies over metal and faces, under needles, windows and lamps: it is drawn as a mask of
// the metal here; on a face it lies under the print's own light.
function dials(st, pr, light) { return (st.housing === false ? '' : coverStreak(light)) + tachometer(st, pr, light) + speedometer(st, pr, light); }

const MPH = (k) => Math.round(k / 1.609344);
const base = { shiftRpm: 8000, limRpm: 8700, redBoost: 1.0, redTorque: 100, page: 'bars', peaks: null, ft: 0, ftPeak: 0, gLat: 0, gLong: 0, speedEnd: 200, stage: 'rest', band: 0 };
const S = [
  { file: '01_idle', rpm: 850, gear: 'N', mph: 0, boost: -0.14, throttle: 0, torque: 0 },
  { file: '02_mid_cruise', rpm: 5200, gear: '4', mph: 118, boost: 0.42, throttle: 42, torque: 58, peaks: [0.88, 1, 0.9] },
  { file: '03_redline_strobe', rpm: 8650, gear: '5', mph: 152, boost: 1.1, throttle: 100, torque: 97, stage: 'limiter', strobeOn: true, band: 1 },
  { file: '04_drift_braking', rpm: 4300, gear: '3', mph: 74, boost: -0.3, throttle: 12, torque: 8, light: -1, peaks: [0.95, 1, 0.97] },
  { file: 'rev_a_rest_6600', rpm: 6600, gear: '4', mph: 127, boost: 0.8, throttle: 100, torque: 82 },
  { file: 'rev_b_buildup_7400', rpm: 7400, gear: '4', mph: 142, boost: 0.95, throttle: 100, torque: 90, stage: 'build', band: 0.45 },
  { file: 'rev_c_shift_8000', rpm: 8050, gear: '4', mph: 153, boost: 0.98, throttle: 100, torque: 93, stage: 'shift', band: 1 },
  { file: 'rev_d_limiter_on', rpm: 8650, gear: '4', mph: 163, boost: 0.98, throttle: 100, torque: 93, stage: 'limiter', strobeOn: true, band: 1 },
  { file: 'rev_e_limiter_off', rpm: 8650, gear: '4', mph: 163, boost: 0.98, throttle: 100, torque: 93, stage: 'limiter', strobeOn: false, band: 1 },
  { file: 'car_6500_rest', rpm: 3800, gear: '3', mph: 60, boost: 0.1, throttle: 30, torque: 40, shiftRpm: 6500, limRpm: 7000 },
  { file: 'car_6500_shift', rpm: 6550, gear: '3', mph: 93, boost: 0.6, throttle: 100, torque: 92, stage: 'shift', band: 1, shiftRpm: 6500, limRpm: 7000 },
  { file: 'car_12500_shift', rpm: 12550, gear: '6', mph: 188, boost: 0, throttle: 100, torque: 96, stage: 'shift', band: 1, shiftRpm: 12500, limRpm: 13000 },
  { file: 'past_the_scale_231mph', rpm: 7000, gear: '6', mph: 231, boost: 0.9, throttle: 100, torque: 88 },
  { file: 'logo_name_TJX', rpm: 5200, gear: '4', mph: 118, boost: 0.42, throttle: 42, torque: 58, logo: 'TJX' },
  { file: 'page_history', rpm: 5200, gear: '4', mph: 118, boost: 0.42, throttle: 42, torque: 58, page: 'history', ft: 9.5, ftPeak: 21.4, histPeak: 1.12 },
  { file: 'page_g', rpm: 4300, gear: '3', mph: 74, boost: -0.3, throttle: 12, torque: 8, page: 'g', gLat: 0.62, gLong: -0.48 },
  { file: 'alt_stock_180mph', rpm: 5200, gear: '4', mph: 118, boost: 0.42, throttle: 42, torque: 58, speedEnd: 180, inner: false },
  { file: 'housing_off', rpm: 5200, gear: '4', mph: 118, boost: 0.42, throttle: 42, torque: 58, peaks: [0.88, 1, 0.9], housing: false },
  { file: 'test_lcd_positive', rpm: 5200, gear: '4', mph: 118, boost: 0.42, throttle: 42, torque: 58, lcd: 'positive' },
];
const only = process.argv.slice(2), dir = path.join(OUT, 'print'); fs.mkdirSync(dir, { recursive: true });
const want = (n) => !only.length || only.some((q) => n.startsWith(q)); let n = 0;
const put = (name, svg) => { fs.writeFileSync(path.join(dir, name + '.svg'), svg); n++; };
for (const s of S) if (want(s.file)) put(s.file, board({ ...base, ...s }));
for (const p of ['StockDay', 'NismoBlack', 'NismoWhite']) if (want('preset_' + p)) put('preset_' + p, board({ ...base, ...S[1], inner: p === 'StockDay' }, p));
console.log('wrote', n, 'boards; print', PRESETS.StockNight.print, lum(PRESETS.StockNight.print).toFixed(3), '; rev marks 0-10 at', [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map((q) => f(revAngle(q * 1000, 10))).join(' '));

function binnacle() { return ''; }
function well() { return ''; }
function screws() { return ''; }
function coverStreak() { return ''; }
function lampBay(st, pr) { return lampBay_board({ ...st, housing: false }, pr); }
function limiterMark(cx, cy, a, st) { return st.stage === 'limiter' && st.strobeOn ? limiterMark_board(cx, cy, a, st) : ''; }
function needle(cx, cy, a, pr, light, under = '') {
  const q = (r, w) => { const [x, y] = pt(cx, cy, r * R, a), n = [-Math.sin(rad(a)), Math.cos(rad(a))]; return f(x + n[0] * w * R) + ',' + f(y + n[1] * w * R); };
  const e = 1.7 / R, half = [[-0.23 - 4.5 / R, 0.0235 + e], [0.42, 0.0165 + e], [0.85 + 1.5 / R, 0.0085 + 1.2 / R]];
  const poly = [...half.map(([r, w]) => q(r, w)), ...half.reverse().map(([r, w]) => q(r, -w))].join(' ');
  return under + '<circle cx="' + f(cx) + '" cy="' + f(cy) + '" r="' + f(0.13 * R) + '" fill="#000"/><polygon points="' + poly + '" fill="#000"/>';
}
function gearWindow(cx, cy, st, pr) {
  // The glass is the plate's: the board's own window without its first four shapes.
  const o = gearWindow_board(cx, cy, st, pr), from = o.indexOf('<path', o.lastIndexOf('stroke-width="1.6"/>'));
  const signs = st.stage === 'shift' || st.stage === 'limiter' ? o.slice(from) : o.slice(o.indexOf('<text'));
  return '<g>' + signs;
}
function odometer(cx, cy, st, pr) {
  const h = 0.285 * R, y = cy + 0.53 * R;
  return T(cx, y + h / 2, String(st.mph), 45, { family: 'Saira Condensed', weight: 800, fill: pr.lcd });
}
function mfd(st, pr) {
  const cx = X(STRIP.cx), leg = { family: 'Saira SemiCondensed', weight: 600, fill: C.legend, slant: 0 }, small = { ...leg, family: 'Saira Condensed' };
  let o = '<g>' + screen(st, pr) + T(cx + 1, Y(STRIP.rev), 'REV.', 11, leg) + T(cx - 34, Y(STRIP.push) + 4, 'TV', 7, leg);
  o += T(cx + 13, Y(STRIP.push) - 6, 'PUSH', 8, small) + T(cx + 13, Y(STRIP.push) + 7, 'ENTER/RESET', 8, small);
  const kx = X(SC.x) + 95, ky = Y(LEDGE) + 8;
  ['DISP', 'RETURN', 'MENU', 'MODE'].forEach((q, i) => { o += T(kx + i * 45 + (i > 1 ? 12 : 0) + 22, ky + 11.5, q, 7.5, leg); });
  return o + '</g>';
}
console.log('needles, degrees clockwise from 12:', JSON.stringify(Object.fromEntries(S.filter((q) => want(q.file)).map((q) => { const st = { ...base, ...q }; return [q.file, [revAngle(st.rpm, revEnd(st.limRpm)) + 90, mphAngle(st.mph, st.speedEnd) + 90].map((v) => +(((v + 180) % 360) - 180).toFixed(2))]; }))));
