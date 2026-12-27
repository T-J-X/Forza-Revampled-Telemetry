// SkylineR34Mfd board v4 generator: 4K SVG boards (3840x2160), drawn offline with
// `visual-review render-svg`. Cockpit anchor (1920, 1835); envelope 1440x560 from (1200, 1515).
//
// v4 answers orch-retro 2026-12-01 findings 1-5, the design sign-off board's findings that a
// board can show (issue #105), and REV-LIMITER-SPEC section 4 (the golden rule: a retro dash
// keeps its own rev device). Layout, from the reference photos (research/references):
//   - the R34's binnacle: tachometer and speedometer side by side on a satin aluminium panel
//     with an arch over each dial (C1, C5, 8.10);
//   - the real MFD housing on the centre-console side (RHD): screen in the left 70 %, the
//     "REV." LED, PUSH ENTER/RESET and the chrome joystick on the right (8.9);
//   - revs: the tach needle, its red zone from the live shift rpm to the limiter, and the
//     REV. LED (M9). The 12-lamp row is gone (it was a foreign device under the rev law).
//   - speed: the speedometer's LCD window (the odometer window, 8.10/16.4) shows the digits.
import fs from 'node:fs';
import path from 'node:path';

const OUT = path.dirname(new URL(import.meta.url).pathname).replace(/^\/([A-Za-z]:)/, '$1');
const AX = 1920, AY = 1835;
const X = (x) => +(AX + x).toFixed(2);
const Y = (y) => +(AY + y).toFixed(2);
const f = (v) => +v.toFixed(2);
const rad = (d) => (d * Math.PI) / 180;
const pt = (cx, cy, r, deg) => [cx + r * Math.cos(rad(deg)), cy + r * Math.sin(rad(deg))];

// ---------- colour helpers (relative luminance in linear light) ----------
const s2l = (c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const l2s = (c) => (c <= 0.0031308 ? c * 12.92 : 1.055 * c ** (1 / 2.4) - 0.055);
const parse = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255);
const hex = (rgb) => '#' + rgb.map((c) => Math.round(Math.max(0, Math.min(1, c)) * 255).toString(16).padStart(2, '0')).join('').toUpperCase();
const lum = (h) => { const [r, g, b] = parse(h).map(s2l); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
/** `h` scaled in linear light so its luminance is at most `cap`. */
const cap = (h, c) => { const l = lum(h); if (l <= c) return h; const k = c / l; return hex(parse(h).map((v) => l2s(s2l(v) * k))); };
/** `h` at `k` of its linear intensity. */
const dim = (h, k) => hex(parse(h).map((v) => l2s(s2l(v) * k)));

// ---------- the palette (sampled from the photos, RESEARCH 8 and 16) ----------
const PRINT_CAP = 0.198;
const PRESETS = {
  StockNight: { face: '#060304', print: cap('#ACB1B7', PRINT_CAP), caption: cap('#6C6064', 0.07), red: '#900D1D', needle: '#FF2E48', lcd: '#E9DDF2', name: 'Stock night' },
  StockDay: { face: '#0E0E10', print: cap('#FFFFFF', PRINT_CAP), caption: cap('#8C8C90', 0.08), red: '#C2381E', needle: '#F0552E', lcd: '#F4F7FB', name: 'Stock day' },
  NismoBlack: { face: '#0A0A0A', print: cap('#FEFB60', PRINT_CAP), caption: cap('#9A9850', 0.08), red: '#B0151E', needle: '#F07020', lcd: '#FFE7A0', name: 'Nismo black' },
  NismoWhite: { face: cap('#E8E8EA', 0.18), print: '#0A0A0A', caption: '#3A3A3E', red: '#B0151E', needle: '#D41E2A', lcd: '#F4F7FB', name: 'Nismo white' },
};
const C = {
  warning: '#FF2D3A', caution: '#FFB020', go: '#2BE37A', ink: '#F4F7FB',
  mfdTop: '#0A0C1A', mfdBottom: '#04050B', grid: '#0E1226', hair: cap('#6A7080', 0.17), hairDim: '#262B40',
  mfdCap: cap('#8A90A0', 0.17), pod: '#141518', podLip: '#26272C', alu: '#4E5156', aluHi: '#8E9298',
  chrome: '#C8CCD2', black: '#000000',
};

// ---------- geometry (local px round the anchor) ----------
const G = {
  env: { x: -720, y: -320, w: 1440, h: 560 },
  mfd: { x: -720, y: -196, w: 470, h: 352, r: 26 },
  screen: { x: -700, y: -150, w: 334, h: 196 },
  rev: { x: -300, y: -134, r: 11 },
  joy: { x: -308, y: -30, r: 34 },
  logo: { x: -533, y: 118, w: 150, h: 34 },
  panel: { x0: -238, x1: 700, y1: 222 },
  tach: { cx: 20, cy: -40, ring: 240, face: 226, tickOut: 212, num: 163 },
  speedo: { cx: 478, cy: -40, ring: 200, face: 186, tickOut: 174, num: 116 },
  win: { top: 46, bottom: 204, halfTop: 82, halfBottom: 70, inset: 7 },
  gearCap: 136,
};

// ---------- SVG building ----------
let defs = [];
let defIds = new Set();
const def = (id, body) => { if (!defIds.has(id)) { defIds.add(id); defs.push(body.replace('$ID', id)); } return `url(#${id})`; };
const T = (x, y, s, size, o = {}) => {
  const anchor = o.anchor || 'middle';
  const fam = o.family || 'Saira';
  const w = o.weight || 600;
  const fill = o.fill || C.ink;
  const skew = o.italic === false ? '' : ` transform="translate(${f(x)} ${f(y)}) skewX(-11) translate(${f(-x)} ${f(-y)})"`;
  const ls = o.ls ? ` letter-spacing="${o.ls}"` : '';
  const op = o.opacity != null ? ` fill-opacity="${o.opacity}"` : '';
  // `size` is the cap height; Saira's cap height is about 0.70 em.
  const fs = f(size / 0.7);
  const by = f(y + size / 2);
  return `<text x="${f(x)}" y="${by}" font-family="${fam}" font-weight="${w}" font-size="${fs}" text-anchor="${anchor}" fill="${fill}"${op}${ls}${skew}>${s}</text>`;
};
const line = (a, b, w, col, cap = 'butt', op) => `<line x1="${f(a[0])}" y1="${f(a[1])}" x2="${f(b[0])}" y2="${f(b[1])}" stroke="${col}" stroke-width="${f(w)}" stroke-linecap="${cap}"${op != null ? ` stroke-opacity="${op}"` : ''}/>`;
const arcPath = (cx, cy, r, a0, a1) => {
  const [x0, y0] = pt(cx, cy, r, a0), [x1, y1] = pt(cx, cy, r, a1);
  const large = Math.abs(a1 - a0) > 180 ? 1 : 0;
  return `M${f(x0)} ${f(y0)} A${f(r)} ${f(r)} 0 ${large} 1 ${f(x1)} ${f(y1)}`;
};

// ---------- parts ----------
function binnacle(light) {
  const { tach: t, speedo: s, panel: p } = G;
  const tx = X(t.cx), ty = Y(t.cy), sx = X(s.cx), sy = Y(s.cy);
  // Satin aluminium: a soft key lobe (upper left, moves with G) over horizontal brushing.
  const lx = X(-120 + light * 160), ly = Y(-300);
  const alu = def('alu', `<radialGradient id="$ID" gradientUnits="userSpaceOnUse" cx="${lx}" cy="${ly}" r="900" fx="${lx}" fy="${ly}"><stop offset="0" stop-color="${cap(C.aluHi, 0.16)}"/><stop offset="0.45" stop-color="${cap(C.alu, 0.075)}"/><stop offset="1" stop-color="${cap('#2E3034', 0.028)}"/></radialGradient>`);
  const brush = def('brush', `<pattern id="$ID" patternUnits="userSpaceOnUse" width="400" height="7"><rect width="400" height="7" fill="none"/><line x1="0" y1="1.5" x2="260" y2="1.5" stroke="#FFFFFF" stroke-opacity="0.035" stroke-width="1"/><line x1="120" y1="4.5" x2="400" y2="4.5" stroke="#000000" stroke-opacity="0.08" stroke-width="1"/><line x1="40" y1="6" x2="180" y2="6" stroke="#FFFFFF" stroke-opacity="0.025" stroke-width="1"/></pattern>`);
  const shape = `<circle cx="${tx}" cy="${ty}" r="${t.ring + 24}"/><circle cx="${sx}" cy="${sy}" r="${s.ring + 24}"/><rect x="${X(p.x0)}" y="${Y(t.cy + 60)}" width="${p.x1 - p.x0}" height="${p.y1 - t.cy - 60}" rx="40"/><rect x="${X(t.cx)}" y="${Y(-200)}" width="${s.cx - t.cx}" height="${p.y1 + 200}"/>`;
  let o = `<g id="binnacle">`;
  o += `<g fill="${alu}">${shape}</g><g fill="url(#brush)">${shape}</g>`;
  // Machined edge: a thin bright line on the key side, dark on the far side.
  // The dials sit in deep round wells: a dark cut with an inner shadow.
  for (const d of [t, s]) {
    o += `<circle cx="${X(d.cx)}" cy="${Y(d.cy)}" r="${d.ring + 9}" fill="#050506"/>`;
    o += `<circle cx="${X(d.cx) + 3}" cy="${Y(d.cy) + 5}" r="${d.ring + 6}" fill="none" stroke="#000" stroke-opacity="0.9" stroke-width="8"/>`;
  }
  return o + `</g>`;
}

function bezel(cx, cy, ring, face, light) {
  const id = `chamfer_${cx}`;
  const [kx, ky] = pt(X(cx), Y(cy), ring, -135 + light * 25);
  const ch = def(id, `<radialGradient id="$ID" gradientUnits="userSpaceOnUse" cx="${f(kx)}" cy="${f(ky)}" r="${ring * 1.3}"><stop offset="0" stop-color="${cap(C.chrome, 0.19)}"/><stop offset="0.25" stop-color="${cap('#6A6E74', 0.05)}"/><stop offset="1" stop-color="#0C0C0E"/></radialGradient>`);
  let o = '';
  o += `<circle cx="${X(cx)}" cy="${Y(cy)}" r="${ring}" fill="#0B0B0C"/>`; // black plastic ring
  o += `<circle cx="${X(cx)}" cy="${Y(cy)}" r="${(ring + face) / 2 + 1}" fill="none" stroke="${ch}" stroke-width="${ring - face - 4}"/>`; // chrome chamfer
  o += `<circle cx="${X(cx)}" cy="${Y(cy)}" r="${face + 1}" fill="none" stroke="#000" stroke-width="2.5"/>`;
  return o;
}

function face(cx, cy, r, pr) {
  const id = `face_${cx}_${pr.name.replace(/ /g, '')}`;
  const g = def(id, `<radialGradient id="$ID" gradientUnits="userSpaceOnUse" cx="${X(cx) - r * 0.35}" cy="${Y(cy) - r * 0.4}" r="${r * 1.6}"><stop offset="0" stop-color="${dim(pr.face, 1.6)}"/><stop offset="1" stop-color="${pr.face}"/></radialGradient>`);
  return `<circle cx="${X(cx)}" cy="${Y(cy)}" r="${r}" fill="${g}"/>`;
}

/** Lens reflection over a dial (F25): one soft Fresnel arc on the key side, under 0.05. */
function lens(cx, cy, r, light) {
  const id = `lensg_${cx}`;
  const a = -135 + light * 25;
  const [x0, y0] = pt(X(cx), Y(cy), r * 0.98, a - 32), [x1, y1] = pt(X(cx), Y(cy), r * 0.98, a + 32);
  const g = def(id, `<linearGradient id="$ID" gradientUnits="userSpaceOnUse" x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0"/><stop offset="0.5" stop-color="#FFFFFF" stop-opacity="0.11"/><stop offset="1" stop-color="#FFFFFF" stop-opacity="0"/></linearGradient>`);
  return `<path d="${arcPath(X(cx), Y(cy), r * 0.93, a - 34, a + 34)}" fill="none" stroke="${g}" stroke-width="${f(r * 0.07)}" stroke-linecap="round"/>`;
}

const TACH_SWEEP = 270;
const tachAngle = (rpm, end) => -225 + TACH_SWEEP * Math.max(0, Math.min(1, rpm / end));

function tach(st, pr, light) {
  const t = G.tach; const cx = X(t.cx), cy = Y(t.cy);
  const shift = st.shiftRpm, lim = st.limRpm;
  // The scale follows the car: a thousand past the limiter's thousand (8,700 -> 10, the R34's own).
  const end = Math.min(20000, Math.max(4000, (Math.ceil(lim / 1000) + 1) * 1000));
  const inZone = (rpm) => rpm >= shift - 1 && rpm <= lim + 1;
  let o = `<g id="Z3 tachometer">`;
  o += bezel(t.cx, t.cy, t.ring, t.face, light);
  o += face(t.cx, t.cy, t.face, pr);
  // The red zone from the live shift rpm to the limiter (RL15): printed band, backlit by the
  // stage (rest: printed ink only; build-up: rising backlight; shift and limiter: full).
  const a0 = tachAngle(shift, end), a1 = tachAngle(lim, end);
  const band = st.band; // 0..1 backlight
  const redInk = cap(pr.red, 0.05);
  o += `<path d="${arcPath(cx, cy, t.tickOut + 5, a0, a1)}" fill="none" stroke="${redInk}" stroke-width="9"/>`;
  if (band > 0) {
    const lit = dim('#FF3B3B', 0.25 + 0.75 * band);
    o += `<path d="${arcPath(cx, cy, t.tickOut + 5, a0, a1)}" fill="none" stroke="${lit}" stroke-width="9" filter="url(#glow6)"/>`;
    o += `<path d="${arcPath(cx, cy, t.tickOut + 5, a0, a1)}" fill="none" stroke="${lit}" stroke-width="7"/>`;
  }
  // The limiter mark: a short white bar at the limiter rpm.
  o += line(pt(cx, cy, t.tickOut - 4, a1), pt(cx, cy, t.tickOut + 12, a1), 4, cap('#FFFFFF', 0.19));
  // Ticks every 250 r/min; red-orange from the shift rpm (printed).
  for (let k = 0; k <= end / 250; k++) {
    const rpm = k * 250, a = tachAngle(rpm, end);
    const [len, w] = k % 4 === 0 ? [28, 7] : k % 2 === 0 ? [20, 4.6] : [13, 3];
    // Red print only inside the live zone (RL15); past the limiter the print is white again.
    const col = inZone(rpm) ? (band > 0.5 ? dim('#FF5A3C', 0.9) : cap('#D8401E', 0.07)) : pr.print;
    o += line(pt(cx, cy, t.tickOut - len, a), pt(cx, cy, t.tickOut, a), w, col);
  }
  for (let k = 0; k <= end / 1000; k++) {
    const rpm = k * 1000, a = tachAngle(rpm, end);
    const [x, y] = pt(cx, cy, t.num, a);
    const red = inZone(rpm);
    o += T(x, y, String(k), 36, { family: 'Saira', weight: 700, fill: red ? cap('#E04A22', 0.15) : pr.print });
  }
  o += T(cx, cy - 86, 'x1000r/min', 17, { family: 'Saira', weight: 600, fill: pr.caption, italic: true });
  o += gearWindow(st, pr);
  o += needle(cx, cy, tachAngle(st.rpm, end), 44, 204, pr, light, 11);
  o += lens(t.cx, t.cy, t.face, light);
  return o + `</g>`;
}

function gearWindow(st, pr) {
  const t = G.tach, w = G.win;
  const cx = X(t.cx), cy = Y(t.cy);
  const top = cy + w.top, bot = cy + w.bottom;
  const frame = `M${f(cx - w.halfTop)} ${f(top)} L${f(cx + w.halfTop)} ${f(top)} L${f(cx + w.halfBottom)} ${f(bot)} Q${f(cx + w.halfBottom)} ${f(bot + 0)} ${f(cx + w.halfBottom - 14)} ${f(bot)} L${f(cx - w.halfBottom + 14)} ${f(bot)} L${f(cx - w.halfBottom)} ${f(bot)} Z`;
  const i = w.inset;
  const lcd = `M${f(cx - w.halfTop + i)} ${f(top + i)} L${f(cx + w.halfTop - i)} ${f(top + i)} L${f(cx + w.halfBottom - i)} ${f(bot - i)} L${f(cx - w.halfBottom + i)} ${f(bot - i)} Z`;
  const lg = def('lcdg', `<linearGradient id="$ID" x1="0" y1="0" x2="0.3" y2="1"><stop offset="0" stop-color="${C.mfdTop}"/><stop offset="1" stop-color="${C.mfdBottom}"/></linearGradient>`);
  let o = `<g id="Z2 gear window">`;
  o += `<path d="${frame}" fill="#111114" stroke="#2A2B30" stroke-width="2" stroke-linejoin="round"/>`;
  o += `<path d="${lcd}" fill="${lg}"/>`;
  // Steady shift cue at the gear (RL20): the window's inner rim lights warm, steady.
  if (st.stage === 'shift' || st.stage === 'limiter') {
    o += `<path d="${lcd}" fill="none" stroke="${C.caution}" stroke-width="3.5" filter="url(#glow4)"/>`;
    o += `<path d="${lcd}" fill="none" stroke="${C.caution}" stroke-width="2.5"/>`;
  }
  const g = st.gear;
  const capPx = g.length > 1 ? G.gearCap * 0.74 : G.gearCap;
  o += T(cx, (top + bot) / 2, g, capPx, { family: 'Saira Condensed', weight: 800, fill: pr.lcd });
  return o + `</g>`;
}

function needle(cx, cy, a, tail, tip, pr, light, hubR) {
  const away = -135 + light * 25 + 180;
  const [sx, sy] = pt(0, 0, 6, away);
  const b0 = pt(cx, cy, -tail, a), b1 = pt(cx, cy, tip, a);
  let o = `<g>`;
  o += `<line x1="${f(b0[0] + sx)}" y1="${f(b0[1] + sy)}" x2="${f(b1[0] + sx)}" y2="${f(b1[1] + sy)}" stroke="#000" stroke-opacity="0.75" stroke-width="9" stroke-linecap="round" filter="url(#blur3)"/>`;
  // Tapered blade: a polygon, wide at the hub, narrow at the tip, with a thin dark edge (F11).
  const n = (w, r) => pt(cx, cy, r, a).map((v, i) => v + (i === 0 ? -Math.sin(rad(a)) : Math.cos(rad(a))) * w);
  const p = [n(5.5, -tail), n(4.2, 0), n(1.4, tip), n(-1.4, tip), n(-4.2, 0), n(-5.5, -tail)];
  const poly = p.map((q) => `${f(q[0])},${f(q[1])}`).join(' ');
  o += `<polygon points="${poly}" fill="${pr.needle}" stroke="#1A0406" stroke-width="1.2" stroke-linejoin="round"/>`;
  o += `<polygon points="${poly}" fill="${pr.needle}" fill-opacity="0.35" filter="url(#glow4)"/>`;
  // Black hub cap with a soft key-side catch.
  const [hx, hy] = pt(cx, cy, hubR * 0.4, -135 + light * 25);
  const hg = def(`hub_${hubR}_${Math.round(light * 10)}`, `<radialGradient id="$ID" gradientUnits="userSpaceOnUse" cx="${f(hx)}" cy="${f(hy)}" r="${hubR * 1.4}"><stop offset="0" stop-color="#5A5C62"/><stop offset="0.35" stop-color="#1A1B1E"/><stop offset="1" stop-color="#050506"/></radialGradient>`);
  o += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${hubR * 2.4}" fill="${hg}"/>`;
  return o + `</g>`;
}

const SPEEDO_END = 320;
const spAngle = (v) => -225 + 270 * Math.max(0, Math.min(1, v / SPEEDO_END));

function speedo(st, pr, light) {
  const s = G.speedo; const cx = X(s.cx), cy = Y(s.cy);
  let o = `<g id="Z4 speedometer">`;
  o += bezel(s.cx, s.cy, s.ring, s.face, light);
  o += face(s.cx, s.cy, s.face, pr);
  for (let v = 0; v <= SPEEDO_END; v += 10) {
    const a = spAngle(v);
    const [len, w] = v % 40 === 0 ? [24, 6] : v % 20 === 0 ? [16, 3.8] : [10, 2.6];
    o += line(pt(cx, cy, s.tickOut - len, a), pt(cx, cy, s.tickOut, a), w, pr.print);
    if (v % 40 === 0 && v > 0) {
      const [x, y] = pt(cx, cy, s.num, a);
      o += T(x, y, String(v), 23, { family: 'Saira', weight: 700, fill: pr.print });
    }
  }
  o += T(cx, cy - 66, 'km/h', 16, { family: 'Saira', weight: 600, fill: pr.caption });
  // The odometer LCD window carries the speed digits (a logged departure: the real one shows
  // the odometer, which the game does not send).
  const ww = 136, wh = 60, wy = 109;
  const lg = def('lcdg', '');
  o += `<rect x="${f(cx - ww / 2 - 7)}" y="${f(cy + wy - 7)}" width="${ww + 14}" height="${wh + 14}" rx="9" fill="#111114" stroke="#2A2B30" stroke-width="2"/>`;
  o += `<rect x="${f(cx - ww / 2)}" y="${f(cy + wy)}" width="${ww}" height="${wh}" rx="5" fill="url(#lcdg)"/>`;
  // Unlit segments' ghost (F13, RetroCyber's lesson): very dim 8s behind the digits.
  o += T(cx + 52, cy + wy + wh / 2, String(st.kmh), 44, { family: 'Saira Condensed', weight: 600, fill: pr.lcd, anchor: 'end' });
  o += needle(cx, cy, spAngle(st.kmh), 36, 168, pr, light, 9);
  o += lens(s.cx, s.cy, s.face, light);
  return o + `</g>`;
}

// ---------- the MFD ----------
function mfd(st, pr, light) {
  const m = G.mfd, sc = G.screen;
  let o = `<g id="Z5 MFD">`;
  // Moulded charcoal housing with its hood lip (8.9), a soft key catch on the lip.
  const hg = def('podg', `<linearGradient id="$ID" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${C.podLip}"/><stop offset="0.12" stop-color="${C.pod}"/><stop offset="1" stop-color="#0B0B0D"/></linearGradient>`);
  o += `<rect x="${X(m.x)}" y="${Y(m.y)}" width="${m.w}" height="${m.h}" rx="${m.r}" fill="${hg}"/>`;
  o += `<path d="M${X(m.x + 24)} ${Y(m.y + 2)} L${X(m.x + m.w - 24)} ${Y(m.y + 2)}" stroke="${cap('#9CA0A8', 0.1)}" stroke-width="2" stroke-opacity="0.7"/>`;
  // The deep bezel step down to the screen.
  o += `<rect x="${X(sc.x - 10)}" y="${Y(sc.y - 10)}" width="${sc.w + 20}" height="${sc.h + 20}" rx="12" fill="#050506" stroke="#1E1F23" stroke-width="2"/>`;
  o += screen(st, pr);
  // Right strip: REV. LED, PUSH ENTER/RESET, the joystick (8.9).
  const r = G.rev;
  o += T(X(r.x + 26), Y(r.y), 'REV.', 11, { family: 'Saira', weight: 600, fill: C.mfdCap, anchor: 'start' });
  o += revLed(st, X(r.x), Y(r.y), r.r);
  o += T(X(G.joy.x), Y(G.joy.y - 54), 'PUSH', 9, { family: 'Saira', weight: 600, fill: C.mfdCap, italic: false });
  o += T(X(G.joy.x), Y(G.joy.y - 42), 'ENTER/RESET', 8, { family: 'Saira', weight: 600, fill: C.mfdCap, italic: false });
  const j = G.joy;
  const jg = def('joy', `<radialGradient id="$ID" cx="0.35" cy="0.3" r="0.8"><stop offset="0" stop-color="${cap('#D0D4DA', 0.17)}"/><stop offset="0.5" stop-color="#3A3C40"/><stop offset="1" stop-color="#0C0C0E"/></radialGradient>`);
  o += `<circle cx="${X(j.x)}" cy="${Y(j.y)}" r="${j.r}" fill="${jg}"/>`;
  o += `<circle cx="${X(j.x)}" cy="${Y(j.y)}" r="${j.r - 8}" fill="#0E0E10"/>`;
  o += `<circle cx="${X(j.x)}" cy="${Y(j.y)}" r="${j.r - 15}" fill="#1C1D20" stroke="#2C2D31" stroke-width="2"/>`;
  // The button row under the screen: DISP RETURN MENU MODE (static, dim).
  const by = sc.y + sc.h + 28;
  ['DISP', 'RETURN', 'MENU', 'MODE'].forEach((s, k) => {
    const bx = sc.x + 20 + k * 82;
    o += `<rect x="${X(bx)}" y="${Y(by)}" width="72" height="20" rx="5" fill="#1A1B1F" stroke="#2A2B30" stroke-width="1.5"/>`;
    o += T(X(bx + 36), Y(by + 10), s, 8, { family: 'Saira', weight: 600, fill: C.mfdCap, italic: false });
  });
  // The logo zone: the car's brand (or the custom name) on the housing's lower bezel, once.
  const L = G.logo;
  o += `<rect x="${X(L.x - L.w / 2)}" y="${Y(L.y - L.h / 2)}" width="${L.w}" height="${L.h}" rx="4" fill="none"/>`;
  // The logo zone (fh6_kit::logo::draw): the live car's brand dial, or the driver's custom name.
  // The board stands each brand in as its wordmark; the code draws the brand's own logo image.
  const lz = st.logo || { text: 'NISSAN', family: 'Michroma', w: 400, ls: 2 };
  o += T(X(L.x), Y(L.y), lz.text, 15, { family: lz.family, weight: lz.w, fill: cap('#B8BCC4', 0.16), italic: false, ls: lz.ls });
  return o + `</g>`;
}

function revLed(st, x, y, r) {
  let o = '';
  o += `<circle cx="${x}" cy="${y}" r="${r + 5}" fill="#0A0A0B" stroke="#303136" stroke-width="2"/>`;
  const live = st.stage === 'shift' || st.stage === 'limiter';
  // The halo is steady in the shift and limiter states; only the 22 px lens strobes (RL13).
  if (live) o += `<circle cx="${x}" cy="${y}" r="${r * 2.2}" fill="${C.warning}" fill-opacity="0.3" filter="url(#glow6)"/>`;
  if (st.stage === 'limiter' && st.strobeOn) {
    // Overdriven on the limiter: a white-hot core with a red rim, apart from the steady red shift.
    const hg = def('ledhot', `<radialGradient id="$ID" cx="0.45" cy="0.42" r="0.62"><stop offset="0" stop-color="#FFFFFF"/><stop offset="0.45" stop-color="#FFE8EC"/><stop offset="0.8" stop-color="#FF6A5A"/><stop offset="1" stop-color="#C0141E"/></radialGradient>`);
    o += `<circle cx="${x}" cy="${y}" r="${r}" fill="${hg}"/>`;
  } else if (st.stage === 'shift') {
    const lg = def('ledlit', `<radialGradient id="$ID" cx="0.42" cy="0.4" r="0.7"><stop offset="0" stop-color="#FFE0D8"/><stop offset="0.35" stop-color="#FF4A3A"/><stop offset="1" stop-color="#B0101C"/></radialGradient>`);
    o += `<circle cx="${x}" cy="${y}" r="${r}" fill="${lg}"/>`;
  } else {
    const lg = def('ledoff', `<radialGradient id="$ID" cx="0.38" cy="0.35" r="0.75"><stop offset="0" stop-color="#4A1418"/><stop offset="0.5" stop-color="#22070A"/><stop offset="1" stop-color="#0E0304"/></radialGradient>`);
    o += `<circle cx="${x}" cy="${y}" r="${r}" fill="${lg}"/>`;
    o += `<circle cx="${x - r * 0.35}" cy="${y - r * 0.4}" r="${r * 0.22}" fill="#FFFFFF" fill-opacity="0.18"/>`;
  }
  return o;
}

const BOOST_MIN = -0.5, BOOST_MAX = 1.2;
const bf = (v) => Math.max(0, Math.min(1, (v - BOOST_MIN) / (BOOST_MAX - BOOST_MIN)));

function screen(st, pr) {
  const sc = G.screen;
  const x0 = X(sc.x), y0 = Y(sc.y);
  const lg = def('scrg', `<linearGradient id="$ID" x1="0" y1="0" x2="0.3" y2="1"><stop offset="0" stop-color="${C.mfdTop}"/><stop offset="1" stop-color="${C.mfdBottom}"/></linearGradient>`);
  let o = `<rect x="${x0}" y="${y0}" width="${sc.w}" height="${sc.h}" rx="4" fill="${lg}"/>`;
  // The 400 x 234 panel's faint pixel grid, as a texture under crisp numbers.
  for (let x = 8; x < sc.w; x += 8) o += `<rect x="${x0 + x}" y="${y0 + 2}" width="1" height="${sc.h - 4}" fill="${C.grid}"/>`;
  for (let y = 8; y < sc.h; y += 8) o += `<rect x="${x0 + 2}" y="${y0 + y}" width="${sc.w - 4}" height="1" fill="${C.grid}"/>`;
  if (st.page === 'history') return o + historyPage(st, pr);
  if (st.page === 'g') return o + gPage(st, pr);
  return o + barPage(st, pr);
}

function barPage(st, pr) {
  const sc = G.screen;
  const x0 = X(sc.x), y0 = Y(sc.y);
  const rows = [
    { cap: 'BOOST', v: st.boost, frac: bf(st.boost), zero: bf(0), mark: bf(st.redBoost), txt: st.boost.toFixed(2), unit: '' },
    { cap: 'THROTTLE', v: st.throttle, frac: st.throttle / 100, zero: 0, mark: null, txt: String(Math.round(st.throttle)), unit: '%' },
    { cap: 'TORQUE', v: st.torque, frac: st.torque / 100, zero: 0, mark: st.redTorque / 100, txt: String(Math.round(st.torque)), unit: '%' },
  ];
  const rh = (sc.h - 8) / 3;
  let o = '';
  rows.forEach((r, k) => {
    const y = y0 + 4 + k * rh + 4, h = rh - 8, cy = y + h / 2;
    const over = r.mark != null && r.frac > r.mark;
    o += `<rect x="${x0 + 6}" y="${f(y)}" width="${sc.w - 12}" height="${f(h)}" rx="3" fill="none" stroke="${C.hair}" stroke-width="2"/>`;
    // Caption cell, inverted past the red mark (steady).
    const cw = 118;
    if (over) o += `<rect x="${x0 + 8}" y="${f(y + 2)}" width="${cw}" height="${f(h - 4)}" fill="${cap('#E8EAF0', 0.32)}"/>`;
    o += T(x0 + 14, cy, r.cap, 14, { family: 'Saira', weight: 700, fill: over ? '#05060B' : C.hair, anchor: 'start' });
    // Bar: green at 60 % (F5) to the mark, warning past it; zero line, mark, peak tick.
    const bx0 = x0 + cw + 18, bx1 = x0 + sc.w - 96;
    const bx = (v) => bx0 + (bx1 - bx0) * Math.max(0, Math.min(1, v));
    const by0 = y + h * 0.3, bh = h * 0.4;
    o += `<rect x="${f(bx0)}" y="${f(by0)}" width="${f(bx1 - bx0)}" height="${f(bh)}" fill="${C.mfdBottom}" stroke="${C.hairDim}" stroke-width="1.5"/>`;
    const lo = Math.min(r.zero, r.frac), hi = Math.max(r.zero, r.frac);
    const m = r.mark ?? 2;
    if (Math.min(hi, m) > lo) o += `<rect x="${f(bx(lo))}" y="${f(by0 + 2)}" width="${f(bx(Math.min(hi, m)) - bx(lo))}" height="${f(bh - 4)}" fill="${dim(C.go, 0.75)}"/>`;
    if (hi > m) o += `<rect x="${f(bx(Math.max(m, lo)))}" y="${f(by0 + 2)}" width="${f(bx(hi) - bx(Math.max(m, lo)))}" height="${f(bh - 4)}" fill="${C.warning}"/>`;
    if (r.zero > 0) o += `<rect x="${f(bx(r.zero) - 1)}" y="${f(by0 - 3)}" width="2" height="${f(bh + 6)}" fill="${C.hair}"/>`;
    if (r.mark != null) o += `<rect x="${f(bx(r.mark) - 1)}" y="${f(by0 - 4)}" width="2" height="${f(bh + 8)}" fill="${dim(C.warning, 0.6)}"/>`;
    if (st.peaks && st.peaks[k] > r.frac + 0.02) o += `<rect x="${f(bx(st.peaks[k]) - 1.5)}" y="${f(by0 - 3)}" width="3" height="${f(bh + 6)}" fill="${dim(C.ink, 0.8)}"/>`;
    // Value, right-aligned; ▲ as a shape past the mark (F18).
    const vx = x0 + sc.w - (r.unit ? 30 : 14);
    o += T(vx, cy, r.txt, 21, { family: 'Saira Condensed', weight: 700, fill: over ? C.warning : pr.lcd, anchor: 'end' });
    if (r.unit) o += T(x0 + sc.w - 14, cy + 4, r.unit, 12, { family: 'Saira', weight: 600, fill: C.mfdCap, anchor: 'end' });
    if (over) {
      const tx = bx1 + 12, ty = cy;
      o += `<polygon points="${f(tx - 8)},${f(ty + 7)} ${f(tx + 8)},${f(ty + 7)} ${f(tx)},${f(ty - 8)}" fill="${C.warning}"/>`;
    }
  });
  return o;
}

function historyPage(st, pr) {
  const sc = G.screen;
  const x0 = X(sc.x), y0 = Y(sc.y);
  let o = '';
  const gx0 = x0 + 40, gx1 = x0 + sc.w * 0.56, gy0 = y0 + 26, gy1 = y0 + sc.h - 30;
  for (let i = 0; i <= 6; i++) o += `<rect x="${f(gx0)}" y="${f(gy0 + (gy1 - gy0) * i / 6)}" width="${f(gx1 - gx0)}" height="1" fill="${C.hairDim}"/>`;
  for (let i = 0; i <= 3; i++) o += `<rect x="${f(gx0 + (gx1 - gx0) * i / 3)}" y="${f(gy0)}" width="1" height="${f(gy1 - gy0)}" fill="${C.hairDim}"/>`;
  o += `<rect x="${f(gx0)}" y="${f(gy0)}" width="${f(gx1 - gx0)}" height="${f(gy1 - gy0)}" fill="none" stroke="${C.hair}" stroke-width="2"/>`;
  const yv = (v) => gy1 - (gy1 - gy0) * bf(v);
  // 30 s of boost: a pull, an upshift dip, a pull past the red mark.
  const N = 90; const pts = [];
  for (let i = 0; i < N; i++) {
    const t = i / (N - 1);
    let v = -0.3 + 0.15 * Math.sin(t * 9);
    if (t > 0.35) v = -0.2 + (t - 0.35) * 3.2;
    if (t > 0.6 && t < 0.64) v = 0.3;
    if (t > 0.64) v = 0.35 + (t - 0.64) * 2.4;
    v = Math.min(v, st.histPeak ?? 1.12);
    pts.push([gx0 + (gx1 - gx0) * t, yv(v), v]);
  }
  const ym = yv(st.redBoost);
  // Shade where the trace crossed the red mark (the signature).
  let shade = '';
  for (let i = 1; i < N; i++) if (pts[i][2] > st.redBoost) shade += `M${f(pts[i - 1][0])} ${f(ym)} L${f(pts[i - 1][0])} ${f(Math.min(pts[i - 1][1], ym))} L${f(pts[i][0])} ${f(pts[i][1])} L${f(pts[i][0])} ${f(ym)} Z `;
  if (shade) o += `<path d="${shade}" fill="${C.warning}" fill-opacity="0.35"/>`;
  o += `<line x1="${f(gx0)}" y1="${f(ym)}" x2="${f(gx1)}" y2="${f(ym)}" stroke="${dim(C.warning, 0.5)}" stroke-width="1.5" stroke-dasharray="5 4"/>`;
  o += `<polyline points="${pts.map((p) => `${f(p[0])},${f(p[1])}`).join(' ')}" fill="none" stroke="${dim(C.go, 0.75)}" stroke-width="3" stroke-linejoin="round"/>`;
  [['1.0', 1], ['0.5', 0.5], ['0', 0], ['-0.5', -0.5]].forEach(([l, v]) => { o += T(gx0 - 6, yv(v), l, 11, { family: 'Saira', weight: 600, fill: C.hair, anchor: 'end' }); });
  ['30', '20', '10', '0'].forEach((l, i) => { o += T(gx0 + (gx1 - gx0) * i / 3, gy1 + 14, l, 11, { family: 'Saira', weight: 600, fill: C.hair }); });
  o += T(gx0 - 28, gy0 - 13, 'BOOST x100kPa', 11, { family: 'Saira', weight: 700, fill: C.mfdCap, anchor: 'start' });
  o += ftorque(st, x0 + sc.w * 0.79, y0 + sc.h * 0.6);
  return o;
}

const FT = [[0, 0], [2, 28], [4, 71], [6, 105], [8, 131], [10, 154], [15, 174], [20, 197], [25, 219], [30, 237], [40, 255], [50, 272]];
const ftDeg = (v) => { v = Math.max(0, Math.min(50, v)); for (let i = 1; i < FT.length; i++) if (v <= FT[i][0]) { const [a0, d0] = FT[i - 1], [a1, d1] = FT[i]; return d0 + (d1 - d0) * (v - a0) / (a1 - a0); } return 272; };
const ftA = (v) => 90 + ftDeg(v);

function ftorque(st, cx, cy) {
  const r = 52;
  let o = '';
  o += `<path d="${arcPath(cx, cy, r - 7, ftA(0), ftA(50))}" fill="none" stroke="${cap('#6E6E6C', 0.09)}" stroke-width="14"/>`;
  for (const [v] of FT) {
    const a = ftA(v);
    o += line(pt(cx, cy, r - 13, a), pt(cx, cy, r, a), 2.6, v >= 40 ? dim(C.warning, 0.55) : C.hair);
  }
  // The real label set (F19), small: 0 to 50 at the real breakpoints, every other one shown.
  for (const v of [0, 4, 10, 20, 40]) { const [x, y] = pt(cx, cy, r + 12, ftA(v)); o += T(x, y, String(v), 10, { family: 'Saira', weight: 600, fill: C.hair }); }
  o += `<path d="M${f(cx)} ${f(cy)} L${f(cx + r + 3)} ${f(cy)} A${r + 3} ${r + 3} 0 0 1 ${f(cx)} ${f(cy + r + 3)} Z" fill="url(#peakg)"/>`;
  def('peakg', `<linearGradient id="$ID" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="${cap('#157A84', 0.12)}"/><stop offset="1" stop-color="#0C4067"/></linearGradient>`);
  o += `<circle cx="${f(cx)}" cy="${f(cy)}" r="13" fill="${cap('#7A7A78', 0.12)}"/>`;
  if (st.ftPeak > 0) o += line([cx, cy], pt(cx, cy, r - 4, ftA(st.ftPeak)), 2.5, C.ink);
  o += line([cx, cy], pt(cx, cy, r - 4, ftA(st.ft)), 3.5, '#F0806C');
  o += `<circle cx="${f(cx)}" cy="${f(cy)}" r="8" fill="${cap('#8A8A88', 0.14)}"/>`;
  o += T(cx + 30, cy + 22, st.ftPeak.toFixed(1), 16, { family: 'Saira Condensed', weight: 700, fill: C.ink });
  o += T(cx + 30, cy + 41, 'PEAK', 8, { family: 'Saira', weight: 700, fill: C.ink });
  o += T(cx - 70, cy - r - 34, 'F-TORQUE x10N·m', 10, { family: 'Saira', weight: 700, fill: C.mfdCap, anchor: 'start' });
  o += T(cx - 70, cy - r - 20, 'MODEL', 9, { family: 'Saira', weight: 700, fill: C.mfdCap, anchor: 'start' });
  return o;
}

function gPage(st) {
  const sc = G.screen;
  const cx = X(sc.x + sc.w / 2), cy = Y(sc.y + sc.h / 2);
  const r = 70;
  let o = '';
  o += `<rect x="${f(cx - r - 10)}" y="${f(cy - 0.5)}" width="${2 * r + 20}" height="1" fill="${C.hairDim}"/><rect x="${f(cx - 0.5)}" y="${f(cy - r - 10)}" width="1" height="${2 * r + 20}" fill="${C.hairDim}"/>`;
  o += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${r / 2}" fill="none" stroke="${C.hairDim}" stroke-width="1.5"/>`;
  const over = Math.hypot(st.gLat, st.gLong) > 1;
  o += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${r}" fill="none" stroke="${over ? C.warning : C.hair}" stroke-width="2"/>`;
  o += `<circle cx="${f(cx + st.gLat * r)}" cy="${f(cy - st.gLong * r)}" r="9" fill="${C.caution}"/>`;
  o += T(X(sc.x + 14), Y(sc.y + 18), 'G', 15, { family: 'Saira', weight: 700, fill: C.mfdCap, anchor: 'start' });
  o += T(X(sc.x + sc.w - 30), Y(sc.y + sc.h - 22), Math.hypot(st.gLat, st.gLong).toFixed(2), 20, { family: 'Saira Condensed', weight: 700, fill: C.ink, anchor: 'end' });
  o += T(X(sc.x + sc.w - 12), Y(sc.y + sc.h - 19), 'g', 12, { family: 'Saira', weight: 600, fill: C.mfdCap, anchor: 'end' });
  return o;
}

// ---------- boards ----------
const FILTERS = `<filter id="glow6" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="6"/></filter><filter id="glow4" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="4"/></filter><filter id="blur3" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="3"/></filter>`;

function board(st, presetName = 'StockNight') {
  defs = []; defIds = new Set();
  const pr = PRESETS[presetName];
  const light = st.light ?? 0;
  const body = binnacle(light) + mfd(st, pr, light) + tach(st, pr, light) + speedo(st, pr, light);
  return `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><defs>${FILTERS}${defs.join('')}</defs><rect width="3840" height="2160" fill="#000000"/>${body}</svg>`;
}

const base = { shiftRpm: 8000, limRpm: 8700, redBoost: 1.0, redTorque: 98, page: 'bars', peaks: null, ft: 0, ftPeak: 0, gLat: 0, gLong: 0 };
const STATES = [
  { file: '01_idle', rpm: 850, gear: 'N', kmh: 0, boost: -0.14, throttle: 0, torque: 0, stage: 'rest', band: 0 },
  { file: '02_mid_cruise', rpm: 5200, gear: '4', kmh: 190, boost: 0.42, throttle: 42, torque: 58, stage: 'rest', band: 0, peaks: [0.88, 1, 0.9] },
  { file: '03_redline_strobe', rpm: 8650, gear: '5', kmh: 245, boost: 1.1, throttle: 100, torque: 97, stage: 'limiter', strobeOn: true, band: 1 },
  { file: '04_drift_braking', rpm: 4300, gear: '3', kmh: 119, boost: -0.3, throttle: 12, torque: 8, stage: 'rest', band: 0, light: -1, peaks: [0.95, 1, 0.97] },
];
const REV = [
  { file: 'rev_a_rest_6600', rpm: 6600, gear: '4', kmh: 205, boost: 0.8, throttle: 100, torque: 82, stage: 'rest', band: 0 },
  { file: 'rev_b_buildup_7400', rpm: 7400, gear: '4', kmh: 228, boost: 0.95, throttle: 100, torque: 90, stage: 'build', band: 0.5 },
  { file: 'rev_c_shift_8000', rpm: 8000, gear: '4', kmh: 246, boost: 0.98, throttle: 100, torque: 93, stage: 'shift', band: 1 },
  { file: 'rev_d_limiter_on', rpm: 8650, gear: '4', kmh: 262, boost: 1.1, throttle: 100, torque: 97, stage: 'limiter', strobeOn: true, band: 1 },
  { file: 'rev_e_limiter_off', rpm: 8650, gear: '4', kmh: 262, boost: 1.1, throttle: 100, torque: 97, stage: 'limiter', strobeOn: false, band: 1 },
];
const EXTRA = [
  // A low-revving car: shift 6,500, limiter 7,000; the scale ends at 8 and only 7 is in the zone.
  { file: 'rev_f_car6500_rest', rpm: 3800, gear: '3', kmh: 96, boost: 0.1, throttle: 30, torque: 40, stage: 'rest', band: 0, shiftRpm: 6500, limRpm: 7000 },
  { file: 'rev_g_car6500_shift', rpm: 6500, gear: '3', kmh: 150, boost: 0.6, throttle: 100, torque: 92, stage: 'shift', band: 1, shiftRpm: 6500, limRpm: 7000 },
  // The logo zone follows the car's brand, or shows the custom name.
  { file: 'logo_porsche', rpm: 5200, gear: '4', kmh: 190, boost: 0.42, throttle: 42, torque: 58, stage: 'rest', band: 0, logo: { text: 'PORSCHE', family: 'Michroma', w: 400, ls: 2 } },
  { file: 'logo_custom_name', rpm: 5200, gear: '4', kmh: 190, boost: 0.42, throttle: 42, torque: 58, stage: 'rest', band: 0, logo: { text: 'TJX', family: 'Saira', w: 600, ls: 3 } },
];
const PAGES = [
  { file: 'page_history', rpm: 5200, gear: '4', kmh: 190, boost: 0.42, throttle: 42, torque: 58, stage: 'rest', band: 0, page: 'history', ft: 9.5, ftPeak: 21.4, histPeak: 1.12 },
  { file: 'page_g', rpm: 4300, gear: '3', kmh: 119, boost: -0.3, throttle: 12, torque: 8, stage: 'rest', band: 0, page: 'g', gLat: 0.62, gLong: -0.48 },
];

const dir = path.join(OUT, 'svg');
fs.mkdirSync(dir, { recursive: true });
const write = (name, svg) => fs.writeFileSync(path.join(dir, name + '.svg'), svg);
for (const s of STATES) write(s.file, board({ ...base, ...s }));
for (const s of REV) write(s.file, board({ ...base, ...s }));
for (const s of PAGES) write(s.file, board({ ...base, ...s }));
for (const s of EXTRA) write(s.file, board({ ...base, ...s }));
for (const p of ['StockDay', 'NismoBlack', 'NismoWhite']) write(`preset_${p}`, board({ ...base, ...STATES[1] }, p));
console.log('wrote', fs.readdirSync(dir).length, 'boards; print', PRESETS.StockNight.print, 'lum', lum(PRESETS.StockNight.print).toFixed(3));
