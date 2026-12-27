// PaganiHorologerie board v4.5, live layer (dash thread, 2026-12-22). Board v4.4 (passed 19:32 UTC) on plate v8, the same parts and shapes in the film's light:
// - Each hand's white end is lacquer with a ridge: the side that faces the light stands at 0.92, the other at 0.42, with a fine line of
//   light along the ridge. On v4.4 it was one flat white bar (film bar, 2026-12-22: "even outlines and flat white hands").
// What v4.4 brought, on plate v7.13:
// - The torque's unit stands on the label's line, in every state, so that nothing jumps and a four-digit figure keeps its room (state 07).
// - Every glow fades out softly: the gear's lines, the rev band, the hub lamp. On v4.3 they were flat bands with a hard edge.
// - The plate: smooth silver centres, hub and buttons without grain, and machined lines that end without a dot at LIFTER and SOFT (A5, A8, A9, A10, G1).
// What v4.3 brought, on the plate the car's photos asked for:
// - The crossbar is 15 px high, not 11 (A1: 9.7 of the screen's 287 px; A7: 30 to 34 of 894).
// - The carbon visor stands far out over the face and shades the metal under it; its weave is 3.1 px (A1, A4, A7).
// - The buttons: a turned face of 0.78, a fine groove, a broad rolled shoulder; no bright ring round the hole (A10, A5).
// - The porthole's plate is satin metal, lighter than the print, its hole with a plain edge (C2, C3, D2).
// - The machined lines are thin dark cuts in light metal, at an even rhythm (A4, A5, A10); they run out round LIFTER and SOFT, which stand on the bare metal (A5, A10).
// - The silver centres have a calm fan of light and no rings (A8, A9); the hub is a light, cool satin metal (A8, A9).
// - The crossbar is a round bar with a soft light along it (D2); the porthole's plate is finely blasted.
// - Each crown wheel throws its own soft shadow on the gilt wheel behind it (every part that moves has one, IM8).
// Board v4.2 (R0 PASS of v4.0 stands) had what a second look at the car's photos and orch-hypercar's gate changed:
// - Hardware: the plate's own mesh, rendered in Blender (look test 3 of plate v7): machined lines 6 px apart, each its own width
//   (reference 01, the only photo with enough px to a line; the 8 px of v4.0 came from moire); the collar with ONE slim polished lip
//   between two satin slopes (A3, A4); turned silver whose light fans out from the hub (A8, A9); a smooth lacquered rim on the brow with
//   the weave only inside (A4, B1); near-black window glass; the blank almond plate over each hub (A8, A9, C3).
// - Porthole: four spokes, one polished domed cap on the wheel's axis, a gilt wheel deep behind, nothing over the rim; cover 52, hole 37,
//   wheel 32, cap 9 (C2, C3, D1, G1; orch-hypercar 11:16).
// - The hand's baton is 8 px wide (measured 8 to 8.5 on A2, A8).
// - The screen in the car's own type and colours (D2, A7, reference 01): a wide geometric sans (Outfit), labels in mixed case and
//   yellow-green, figures and scales in cream, the neighbouring gears yellow-green on a faint glow, lines that fade out at their ends.
// - The red end of the rev counter is print, as on the car (E1, C2): the figure and the heavy ticks from the live shift point up, dark red
//   at rest (relative luminance 0.17), lit with the shift cue and steady from there on. The drawn dim red band is gone (Lead · Design 12:35).
// Unchanged: every zone, the numerals (the car's stencil figures), both sweeps, the rev indication, mph first (TJX: "we do mph").
import fs from 'node:fs';
const [OUT, FONTS, LOGO] = process.argv.slice(2);
const E = [1200, 1515], LX = 1200 + 261, RX = 1200 + 1179, DY = 1515 + 337, CX = 1920;
const TIP_ON = '#FFE8EC', TIP_OFF = '#3A1612', TIP_DEG = 11;
const C = { ink: '#E8DEC8', live: '#F3E9D3', hero: '#F4F7FB', inkDim: '#8F8676', cyan: '#3FE0FF', yel: '#FFD24A', red: '#FF2D3A', redRest: '#E0241A', redLit: '#FF5B45', warm: '#FFE9C2', line: '#C9CCD6', green: '#A2B24C' };
const rad = d => d * Math.PI / 180, f = n => n.toFixed(2);
const P = (cx, cy, r, deg) => [cx + r * Math.sin(rad(deg)), cy - r * Math.cos(rad(deg))];
const tick = (cx, cy, r0, r1, a, w, col, op = 1) => { const [x0, y0] = P(cx, cy, r0, a), [x1, y1] = P(cx, cy, r1, a); return `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${col}" stroke-width="${w}" stroke-opacity="${op}"/>`; };
const T = (str, x, y, size, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Outfit'}" font-weight="${o.w || 600}" font-size="${f(size)}" fill="${o.c || C.ink}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}"${o.rot ? ` transform="rotate(${o.rot} ${f(x)} ${f(y)})"` : ''}>${str}</text>`;
const arc = (cx, cy, r, a0, a1, w, col, op = 1) => { const [x0, y0] = P(cx, cy, r, a0), [x1, y1] = P(cx, cy, r, a1); return `<path d="M${f(x0)} ${f(y0)} A${f(r)} ${f(r)} 0 ${a1 - a0 > 180 ? 1 : 0} 1 ${f(x1)} ${f(y1)}" stroke="${col}" stroke-width="${w}" stroke-opacity="${op}" fill="none"/>`; };
let LAYERS = [];
const img = (file, x, y, w, h, deg = 0, top = false) => { LAYERS.push({ file, x, y, w, h, deg, top }); };
const sprite = (file, cx, cy, size, deg, top = false) => img(file, cx - size / 2, cy - size / 2, size, size, deg, top);

const A0 = -135, SWEEP = 270;
const rev = { full: 7, a: k => A0 + SWEEP * k / 7 }, LIMIT = 6.7;
const speed = (max, tick, unit, ends) => ({ ends, a: v => A0 + SWEEP * v / max, max, nums: [0, ...Array.from({ length: Math.ceil((max - 20) / 30) + 1 }, (_, i) => Math.min(20 + 30 * i, max))], tick, unit });
const SPEED = { 'km/h': speed(370, 10, 'Km/h', 3), mph: speed(230, 5, 'Mph', 0) };
// The numerals: strokes in units of the cap height, x right, y down; width first.
const Wd = 0.30, SW = 0.115, l = SW / 2, r = Wd - l, m = Wd / 2, t = l, b = 1 - l, q = 0.078;
const mirrorX = p => p.map(([x, y]) => [Wd - x, y]);
const half = [[q, t], [0.062, 0.09], [l, 0.15], [l, 0.85], [0.062, 0.91], [q, b]];
const waist = [[q, t], [0.062, 0.09], [l, 0.15], [l, 0.36], [0.07, 0.425], [0.083, 0.47], [0.07, 0.515], [l, 0.58], [l, 0.85], [0.062, 0.91], [q, b]];
const bowl = [[r, 0.85], [0.222, 0.922], [m, b], [0.078, 0.922], [l, 0.85]];
const six = [[r, 0.31], [r, 0.15], [0.222, 0.078], [m, t], [0.078, 0.078], [l, 0.15], ...bowl.slice().reverse(), [r, 0.50], [0.235, 0.455], [0.175, 0.435]];
const DIGITS = [
  [Wd, [half, mirrorX(half)]],
  [0.19, [[[0.05, 0.12], [0.19 - l, t + 0.012], [0.19 - l, b]]]],
  [Wd, [[[l, 0.29], [l, 0.15], [0.078, 0.078], [m, t], [0.222, 0.078], [r, 0.15], [r, 0.31], [0.222, 0.42], [0.10, 0.66], [0.065, 0.77], [l, 0.86], [l, b], [r + 0.02, b]]]],
  [Wd, [[[l, 0.26], [l, 0.15], [0.078, 0.078], [m, t], [0.222, 0.078], [r, 0.15], [r, 0.38], [0.222, 0.45], [0.16, 0.48], [0.222, 0.51], [r, 0.58], ...bowl, [l, 0.74]]]],
  [0.31, [[[0.205, t], [0.062, 0.70], [0.062, 0.755], [0.255, 0.755]], [[0.215, 0.40], [0.215, b]]]],
  [Wd, [[[r, t], [l + 0.01, t], [l + 0.006, 0.42], [0.09, 0.395], [0.16, 0.385], [0.222, 0.415], [r, 0.49], ...bowl, [l, 0.74]]]],
  [Wd, [six]],
  [Wd, [[[0.04, t], [r, t], [r, 0.13], [0.205, 0.42], [0.145, 0.72], [0.13, b]]]],
  [Wd, [waist, mirrorX(waist)]],
  [Wd, [six.map(([x, y]) => [Wd - x, 1 - y])]],
];
const GAP = 0.07;
// a number, centred on (x, y), its cap height cap
const figures = (str, x, y, cap, col) => { const ds = [...str].map(c => DIGITS[+c]), w = ds.reduce((a, d) => a + d[0] + GAP, -GAP); let u = -w / 2, out = ''; for (const [dw, strokes] of ds) { for (const p of strokes) out += 'M' + p.map(([px, py]) => f(x + (u + px) * cap) + ' ' + f(y + (py - 0.5) * cap)).join('L'); u += dw + GAP; } return `<path d="${out}" fill="none" stroke="${col}" stroke-width="${f(SW * cap)}" stroke-linecap="round" stroke-linejoin="round"/>`; };
// a numeral keeps clear of the pins at 9 and 3 o'clock; one that would sit on a pin moves up
// a lit part's glow: its light at the part's edge fades softly to nothing. A wider stroke of the same line, blurred: the numbers give
// 0.28 of the light at the edge and a softness of 5 px (gear lines, rev band), 0.3 and 3.2 px (hub lamp), to within 0.005
const GLOW = { line: [16.25, 3.75, 0.305], band: [22.5, 3.55, 0.298], hub: [10.25, 2.33, 0.324] };
const glow = (part, draw) => { const [w, , op] = GLOW[part]; return `<g opacity="${op}"><g filter="url(#glow-${part})">${draw(w)}</g></g>`; };
const GLOWS = '<defs>' + Object.entries(GLOW).map(([n, [, soft]]) => `<filter id="glow-${n}" x="1200" y="1515" width="1440" height="640" filterUnits="userSpaceOnUse" color-interpolation-filters="sRGB"><feGaussianBlur stdDeviation="${soft}"/></filter>`).join('') + '</defs>';
const PIN_CLEAR = 11.8, NUM_R = 118.6;
const clear = a => { for (const pin of [-90, 90]) { const d = a - pin; if (Math.abs(d) < 14) { const up = -Math.sign(pin); return pin + PIN_CLEAR * (d === 0 ? up : Math.sign(d)); } } return a; };
const rimLight = (cx, id) => `<defs><linearGradient id="rim${id}" x1="0" y1="${DY - 171}" x2="0" y2="${DY + 171}" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#FFFFFF"/><stop offset="1" stop-color="#B9A8FF"/></linearGradient></defs><circle cx="${cx}" cy="${DY}" r="171" fill="none" stroke="url(#rim${id})" stroke-width="3" stroke-opacity="0.19"/>`;
const engrave = (cx, a, b) => { const x = cx - (b ? 45 : 50), y = DY + 24; return `<g transform="rotate(-17 ${x} ${y})">` + T(a, x, y, b ? 13 : 16, { font: 'STIX Two Text', w: 700, c: '#050506', op: 0.9, ls: 0.5 }) + (b ? T(b, x, y + 12, 13, { font: 'STIX Two Text', w: 700, c: '#050506', op: 0.9, ls: 0.5 }) : '') + '</g>'; };
// the hand: its shadow under the sprite, its lit baton over it
const hand = (cx, deg) => { sprite('needle_k0.png', cx, DY, 312, deg, true); const p = 'M-4.5 -20 L-4.5 -74 Q-4 -80 -2.3 -85 L-2.3 -101 L-4 -101 L-4 -148 L4 -148 L4 -101 L2.3 -101 L2.3 -85 Q4 -80 4.5 -74 L4.5 -20 Z'; return `<g filter="url(#sh)"><g transform="translate(3.5 3.5)"><g transform="translate(${cx} ${DY}) rotate(${f(deg)})"><path d="${p}" fill="#000" fill-opacity="0.75"/><path d="M-9 28 L-11 54 L11 54 L9 28 Z" fill="none" stroke="#000" stroke-opacity="0.7" stroke-width="4"/></g></g></g>`; };
// the hand's white end: two sides under the plate's light, which comes from the upper left, and the ridge between them
const HAND_LIT = 0.92, HAND_SHADE = 0.42, HAND_RIDGE = 0.86, KEY_DEG = -135;
const facing = (deg, side) => HAND_SHADE + (HAND_LIT - HAND_SHADE) * (0.5 + 0.5 * side * Math.cos((deg - KEY_DEG) * Math.PI / 180));
const white = l => { const v = Math.round(255 * (1.055 * l ** (1 / 2.4) - 0.055)); return `rgb(${v},${v},${v})`; };
const baton = (cx, deg) => { const id = 'baton' + Math.round(cx), l = white(facing(deg, -1)), r = white(facing(deg, 1)); return `<defs><linearGradient id="${id}">` + [[0, l], [0.43, l], [0.5, white(HAND_RIDGE)], [0.57, r], [1, r]].map(([o, c]) => `<stop offset="${o}" stop-color="${c}"/>`).join('') + `</linearGradient></defs><g transform="translate(${cx} ${DY}) rotate(${f(deg)})"><rect x="-3.6" y="-146.6" width="7.2" height="44.2" rx="1" fill="url(#${id})"/></g>`; };
const DEFS = `<defs><filter id="sh" x="0" y="0" width="3840" height="2160" filterUnits="userSpaceOnUse"><feGaussianBlur stdDeviation="2.6"/></filter><filter id="sw" x="0" y="0" width="3840" height="2160" filterUnits="userSpaceOnUse"><feGaussianBlur stdDeviation="1.4"/></filter></defs>`;
// the crown wheel's own shadow on the gilt wheel and the floor behind it: it goes with the wheel, away from the light, and ends at the hole's edge
const wheelShade = (cx, deg) => { const y = DY + PORT_Y, id = 'hole' + Math.round(cx); return `<defs><clipPath id="${id}"><circle cx="${cx}" cy="${y}" r="37"/></clipPath></defs><g clip-path="url(#${id})"><g filter="url(#sw)" stroke="#000" stroke-opacity="0.55" fill="none"><g transform="translate(${f(cx + 2.1)} ${f(y + 2.1)}) rotate(${f(deg)})"><circle r="27.6" stroke-width="6"/>` + [24.9, 114.9].map(a => `<path d="M0 -26 L0 26" transform="rotate(${a})" stroke-width="4.4"/>`).join('') + '</g></g></g>'; };

const dialNumerals = (cx, list, cap, col) => list.map(([a, t, c]) => { const [x, y] = P(cx, DY, NUM_R, clear(a)); return figures(t, x, y, cap, c || col); }).join('');
const T_IN = 140.4, T_LONG = 154, T_SHORT = 150.2, PORT_Y = 122;
function tach(st) {
  const cx = LX, sh = st.shift / 1000, now = st.rpm / 1000, hot = st.phase === 'shift' || st.phase === 'limiter', red = hot ? C.redLit : C.redRest; let s = rimLight(cx, 'T') + `<defs><radialGradient id="redG"><stop offset="0" stop-color="${C.red}" stop-opacity="0.26"/><stop offset="1" stop-color="${C.red}" stop-opacity="0"/></radialGradient></defs>`;
  if (now > 0.85 * sh && st.phase !== 'top') { // in the last gear nothing builds up (RL17)
    const a1 = rev.a(Math.min(now, LIMIT)), a0 = rev.a(0.85 * sh), col = st.phase === 'limiter' ? C.red : st.phase === 'shift' ? C.warm : C.ink;
    if (st.phase !== 'build') s += glow('band', w => arc(cx, DY, 162.35, a0, a1, w, col));
    s += arc(cx, DY, 162.35, a0, a1, 11, col, st.phase === 'build' ? 0.85 : 1);
    
    if (st.phase === 'limiter') { const t1 = rev.a(LIMIT), t0 = t1 - TIP_DEG; s += arc(cx, DY, 162.35, t0 - 1.5, t1, 13, '#000'); s += st.tip === 'on' ? arc(cx, DY, 162.35, t0, t1, 11, TIP_ON) + arc(cx, DY, 162.35, t0 + 2, t1 - 2, 5, '#FFFFFF') : arc(cx, DY, 162.35, t0, t1, 11, TIP_OFF); }
  }
  for (let i = 0; i <= 28; i++) { const k = i / 4, major = i % 4 === 0; const end = k >= sh; if (end && hot) for (const g of [1, 2, 3, 4, 5]) s += tick(cx, DY, T_IN - 1.4 * g, T_LONG + 1.4 * g, rev.a(k), 4.2 + 2.8 * g, C.red, 0.055); s += tick(cx, DY, T_IN, major || end ? T_LONG : T_SHORT, rev.a(k), end ? 4.2 : major ? 3.4 : 2.4, end ? red : C.ink, end ? 1 : major ? 0.95 : 0.7); }
  if (hot) for (let k = Math.ceil(sh); k <= 7; k++) { const [x, y] = P(cx, DY, NUM_R, clear(rev.a(k) + (k === 7 ? -5 : 0))); s += `<circle cx="${f(x)}" cy="${f(y)}" r="26" fill="url(#redG)"/>`; }
  s += dialNumerals(cx, Array.from({ length: 8 }, (_, k) => [rev.a(k) + (k === 0 ? 5 : k === 7 ? -5 : 0), String(k), k >= sh ? red : 0]), 29, C.ink) + engrave(cx, 'RPM', '×1000');
  s += wheelShade(cx, now * 36); sprite('crown_wheel_k0.png', cx, DY + PORT_Y, 70, now * 36, true); sprite('port_bearing_k0.png', cx, DY + PORT_Y, 28, 0, true);
  s += hand(cx, rev.a(Math.min(now, 7.1))); sprite('hub_k0.png', cx, DY, 64, 0, true);
  return s;
}
function speedo(st) {
  const cx = RX, S = SPEED[st.unit]; let s = rimLight(cx, 'S');
  for (let v = 0; v <= S.max; v += S.tick) { const major = S.nums.includes(v); s += tick(cx, DY, T_IN, major ? T_LONG : T_SHORT, S.a(v), major ? 3.2 : 2.4, C.ink, major ? 0.95 : 0.7); }
  s += dialNumerals(cx, S.nums.map(v => [S.a(v) + S.ends * (v === 0 ? -1 : v === S.max ? 1 : 0), String(v)]), 25, C.ink) + engrave(cx, S.unit);
  { const deg = 432 * Math.min(st.v, S.max * 1.02) / S.max; s += wheelShade(cx, deg); sprite('crown_wheel_k0.png', cx, DY + PORT_Y, 70, deg, true); sprite('port_bearing_k0.png', cx, DY + PORT_Y, 28, 0, true); }
  s += hand(cx, S.a(Math.min(st.v, S.max * 1.02))); sprite('hub_k0.png', cx, DY, 64, 0, true);
  return s;
}
// the lamp on the hub's bevel: warm at the shift, steady red on the limiter (RL12); over the hub sprite
const ring = (w, c, op = 1) => `<circle cx="${LX}" cy="${DY}" r="27" fill="none" stroke="${c}" stroke-width="${w}" stroke-opacity="${op}"/>`;
const lamp = st => { if (st.phase !== 'shift' && st.phase !== 'limiter') return ''; const c = st.phase === 'limiter' ? C.red : C.warm; return glow('hub', w => ring(w, c)) + ring(3, c); };

const SX0 = E[0] + 499, SX1 = E[0] + 941, Y = y => E[1] + y;
// one gear capsule: two bowed lines from under the crossbar to the logo, 9 px of bow (A7, D2)
const DRUM = { y0: 166, y1: 412, x: 84, bow: 9 };
const capsule = (side, w, col, op) => { const x = CX + side * DRUM.x, y0 = Y(DRUM.y0), y1 = Y(DRUM.y1), h = (y1 - y0) / 2, r = (h * h + DRUM.bow * DRUM.bow) / (2 * DRUM.bow), xi = x - side * DRUM.bow; return `<path d="M${f(xi)} ${f(y0)} A${f(r)} ${f(r)} 0 0 ${side < 0 ? 0 : 1} ${f(xi)} ${f(y1)}" fill="none" stroke="url(#lineG${col.slice(1)})" stroke-width="${w}" stroke-opacity="${op}" stroke-linecap="round"/>`; };
const lineG = col => `<defs><linearGradient id="lineG${col.slice(1)}" x1="0" y1="${Y(DRUM.y0)}" x2="0" y2="${Y(DRUM.y1)}" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="${col}" stop-opacity="0"/><stop offset="0.16" stop-color="${col}"/><stop offset="0.84" stop-color="${col}"/><stop offset="1" stop-color="${col}" stop-opacity="0"/></linearGradient></defs>`;
function drum(st) {
  const w = 150, x = CX - w / 2, y0 = Y(DRUM.y0), h = DRUM.y1 - DRUM.y0, mid = y0 + h / 2, lim = st.phase === 'limiter', sh = st.phase === 'shift';
  let s = `<defs><linearGradient id="fadeG" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#000"/><stop offset="0.1" stop-color="#000" stop-opacity="0"/><stop offset="0.9" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000"/></linearGradient><radialGradient id="glowG" cx="0.5" cy="0.5" r="0.5"><stop offset="0" stop-color="#A2B24C" stop-opacity="0.27"/><stop offset="0.55" stop-color="#A2B24C" stop-opacity="0.09"/><stop offset="1" stop-color="#A2B24C" stop-opacity="0"/></radialGradient><clipPath id="drumClip"><rect x="${x}" y="${y0}" width="${w}" height="${h}"/></clipPath></defs><rect x="${x}" y="${y0}" width="${w}" height="${h}" fill="url(#glowG)"/><g clip-path="url(#drumClip)">`;
  s += T(st.gPrev, CX, mid - 102 + 17, 46, { w: 600, c: C.green, op: 0.62 }) + T(st.gear, CX, mid + 59, 168 * Math.min(1, 1 / st.gear.length ** 0.32), { w: 600, c: C.hero }) + T(st.gNext, CX, mid + 102 + 17, 46, { w: 600, c: C.green, op: 0.62 }) + `<rect x="${x}" y="${y0}" width="${w}" height="${h}" fill="url(#fadeG)"/></g>`;
  const col = lim ? C.red : sh ? C.warm : C.line;
  s += lineG(col); for (const k of [-1, 1]) s += (lim || sh ? glow('line', w => capsule(k, w, col, 1)) : '') + capsule(k, lim || sh ? 5 : 2.8, col, lim || sh ? 1 : 0.55);
  return s;
}
const icon = { // drawn from the photo at 5x, as plain strokes
  boost: (x, y) => `<g transform="translate(${x} ${y})" fill="none" stroke="${C.ink}" stroke-width="2.4" stroke-opacity="0.8"><circle r="7"/><circle r="2.4"/><path d="M0 -7 H13 M5.5 -4.4 H13"/></g>`,
  fuel: (x, y, c) => `<g transform="translate(${x} ${y})" fill="none" stroke="${c}" stroke-width="2.2" stroke-opacity="0.85"><path d="M-7 8 V-8 H3 V8 M-9 8 H5 M-7 -1 H3 M3 -4 L7 -1 V5 Q7 7.5 9.5 7.5 Q11 7.5 11 5 V-3 L7.5 -7"/></g>`,
};
function strip(st) { // over the crossbar: boost bar, speed, fuel bar
  const x0 = SX0 + 26, w = 96, xr = SX1 - 26 - w, yb = Y(124), mph = st.unit === 'mph'; let s = '';
  const max = mph ? 30 : 2, bv = Math.max(0, Math.min(1, st.boost * (mph ? 14.504 : 1) / max));
  s += `<rect x="${x0}" y="${yb}" width="${w}" height="6" fill="#23262B"/><rect x="${x0}" y="${yb}" width="${f(w * bv)}" height="6" fill="${C.live}"/>` + [0, 0.5, 1].map(k => `<rect x="${f(x0 + (w - 1.6) * k)}" y="${yb + 6}" width="1.6" height="5" fill="${C.ink}" fill-opacity="0.7"/>`).join('');
  for (const [i, t] of (mph ? ['0', '15', '30'] : ['0', '1', '2']).entries()) s += T(t, x0 + w * i / 2, yb - 8, 20, { a: ['start', 'middle', 'end'][i], w: 500 });
  s += icon.boost(x0 + 32, yb - 37) + T(mph ? 'psi' : 'bar', x0 + 52, yb - 32, 18, { a: 'start', w: 500, c: C.green });
  const v = String(Math.round(st.v)); s += [...v].reverse().map((d, i) => T(d, CX + 28 - 35.4 * (i + 0.5), Y(131), 60, { w: 500, c: C.hero })).join('') + T(st.unit, CX + 42, Y(131), 19, { a: 'start', w: 500, c: C.green });
  if (st.fuel > 0 && st.fuel < 0.995) { const low = st.fuel < 0.12, c = low ? C.red : C.live; s += `<rect x="${xr}" y="${yb}" width="${w}" height="6" fill="#23262B"/><rect x="${xr}" y="${yb}" width="${f(w * st.fuel)}" height="6" fill="${c}"/>` + [0, 0.5, 1].map(k => `<rect x="${f(xr + (w - 1.6) * k)}" y="${yb + 6}" width="1.6" height="5" fill="${C.ink}" fill-opacity="0.7"/>`).join('') + T('E', xr, yb - 8, 20, { a: 'start', w: 500 }) + T('1/2', xr + w / 2, yb - 8, 20, { w: 500 }) + T('F', xr + w, yb - 8, 20, { a: 'end', w: 500 }) + icon.fuel(xr + w - 34, yb - 39, low ? C.red : C.ink); }
  return s;
}
function screen(st) {
  const lx = SX0 + 26, rx = SX1 - 26, mph = st.unit === 'mph', Wk = st.kw, nm = st.rpm > 300 ? st.kw * 9549 / st.rpm : 0;
  const val = (v, u) => `${v}<tspan font-size="17" font-weight="500" dx="3" fill="${C.ink}">${u}</tspan>`;
  const row = (x, y, k, v, c, a) => T(k, x, y, 20, { a, c: C.green, w: 500 }) + T(v, x, y + 34, String(v).replace(/<.*?>/g, '').length > 8 ? 31 : 34, { a, c: C.live, w: 600 });
  const beside = u => `<tspan font-size="17" font-weight="500" dx="4" fill="${C.ink}">${u}</tspan>`;
  let s = strip(st) + drum(st);
  s += row(lx, Y(216), 'Torque' + beside(mph ? 'lb-ft' : 'Nm'), String(Math.round(mph ? nm * 0.7376 : nm)), C.cyan, 'start') + row(lx, Y(318), 'Power', mph ? val(Math.round(Wk * 1.341), 'hp') : val(Wk, 'kW'), C.cyan, 'start');
  s += st.tyre ? row(rx, Y(216), 'Tyres', mph ? val(Math.round(st.tyre * 1.8 + 32), '°F') : val(st.tyre, '°C'), C.yel, 'end') : row(rx, Y(216), 'Lateral', val(st.glat.toFixed(2), 'g'), C.yel, 'end');
  s += st.trip ? row(rx, Y(318), 'Trip', mph ? val((st.trip * 0.6214).toFixed(1), 'mi') : val(st.trip.toFixed(1), 'km'), C.yel, 'end') : row(rx, Y(318), 'Accel', val(st.glon.toFixed(2), 'g'), C.yel, 'end');
  // the logo zone: 250 x 44 px, TJX's pearl logo at the size a car's logo gets there (its own colour, at 0.60 of its own light; TJX and Lead · Design, 2026-12-22)
  s += `<image x="${CX - 37.465}" y="${Y(447) - 17.600}" width="74.929" height="33.440" opacity="0.80" preserveAspectRatio="none" href="data:image/png;base64,${logo}"/>`;
  return s;
}
const base = { shift: 6200, key: 0, glat: 0, glon: 0, unit: 'mph' };
const states = [
  { ...base, id: '01_idle', phase: 'idle', gear: 'N', gPrev: 'R', gNext: '1', v: 0, rpm: 850, fuel: 0.8, boost: 0, kw: 0, tyre: 34, trip: 12.4 },
  { ...base, id: '02_mid_cruise', phase: 'cruise', gear: '4', gPrev: '3', gNext: '5', v: 80, rpm: 3600, fuel: 0.62, boost: 0.8, kw: 214, tyre: 71, trip: 18.1 },
  { ...base, id: '02b_mid_cruise_kmh', unit: 'km/h', phase: 'cruise', gear: '4', gPrev: '3', gNext: '5', v: 128, rpm: 3600, fuel: 0.62, boost: 0.8, kw: 214, tyre: 71, trip: 18.1 },
  { ...base, id: '03_build_up', phase: 'build', gear: '4', gPrev: '3', gNext: '5', v: 109, rpm: 5700, fuel: 0.6, boost: 1.4, kw: 520, tyre: 78, trip: 18.6 },
  { ...base, id: '04_shift', phase: 'shift', gear: '4', gPrev: '3', gNext: '5', v: 119, rpm: 6250, fuel: 0.58, boost: 1.6, kw: 600, tyre: 80, trip: 18.7 },
  { ...base, id: '05_limiter', tip: 'on', phase: 'limiter', gear: '5', gPrev: '4', gNext: '6', v: 153, rpm: 6700, fuel: 0.55, boost: 1.6, kw: 631, tyre: 84, trip: 19.3 },
  { ...base, id: '05b_limiter_off', tip: 'off', phase: 'limiter', gear: '5', gPrev: '4', gNext: '6', v: 153, rpm: 6700, fuel: 0.55, boost: 1.6, kw: 631, tyre: 84, trip: 19.3 },
  { ...base, id: '06_drift_braking', phase: 'cruise', gear: '3', gPrev: '2', gNext: '4', v: 60, rpm: 4150, fuel: 0.5, boost: 0.3, kw: 88, tyre: 0, trip: 0, glat: 1.12, glon: -0.84 },
  { ...base, id: '07_four_digit_torque', phase: 'shift', gear: '6', gPrev: '5', gNext: '7', v: 187, rpm: 6250, fuel: 0.09, boost: 2.1, kw: 1100, tyre: 0, trip: 0, glat: 0.08, glon: 0.62 },
  // a car's known top gear, past the shift point: nothing under the gear, no build-up and no shift look (RL17)
  { ...base, id: '08_top_gear', phase: 'top', gear: '7', gPrev: '6', gNext: '', v: 214, rpm: 6450, fuel: 0.41, boost: 1.6, kw: 625, tyre: 88, trip: 21.7 },
];
fs.mkdirSync(OUT, { recursive: true });
const b64 = p => fs.readFileSync(p).toString('base64'), logo = b64(LOGO);
const face = (n, w, p) => `@font-face{font-family:'${n}';font-weight:${w};src:url(data:font/ttf;base64,${b64(`${FONTS}/${p}`)})}`;
const css = `<style>${face('Outfit', '100 900', 'outfit/Outfit[wght].ttf')}${face('STIX Two Text', '400 700', 'stix-two-text/STIXTwoText[wght].ttf')}</style>`;
for (const st of states) {
  LAYERS = []; img('hw_k0.png', E[0], E[1], 1440, 560);
  const body = DEFS + screen(st) + tach(st) + speedo(st), svg = x => `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${css}${GLOWS}${x}</svg>`;
  fs.writeFileSync(`${OUT}/${st.id}.svg`, svg(body)); fs.writeFileSync(`${OUT}/${st.id}.top.svg`, svg(baton(LX, rev.a(Math.min(st.rpm / 1000, 7.1))) + baton(RX, SPEED[st.unit].a(Math.min(st.v, SPEED[st.unit].max * 1.02))) + lamp(st)));
  LAYERS.push({ file: `../top_${st.id}.png`, x: 0, y: 0, w: 3840, h: 2160, deg: 0, top: true });
  fs.writeFileSync(`${OUT}/${st.id}.layers.json`, JSON.stringify(LAYERS));
}
console.log('ok', states.length);
