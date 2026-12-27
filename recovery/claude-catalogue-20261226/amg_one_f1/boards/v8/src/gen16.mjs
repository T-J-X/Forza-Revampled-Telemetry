// AmgOneF1 v8 live layer: node gen9.mjs <state json> <out prefix>   writes <prefix>_norm.svg (transparent) and <prefix>_glow.svg (added light)
import fs from 'node:fs'; import path from 'node:path'; import { fileURLToPath } from 'node:url';
const HERE = path.dirname(fileURLToPath(import.meta.url)), st = JSON.parse(fs.readFileSync(process.argv[2], 'utf8')), OUT = process.argv[3];
const PATHS = JSON.parse(fs.readFileSync(HERE + '/paths.json', 'utf8'));
const AX = 1920, AY = 1835, VPY = -64, LINE = -232, KX = 1.3, X0 = -590, X1 = 590, LIM = st.limiter, SHIFT = st.shift;
const f = n => (+n).toFixed(2), X = x => f(AX + x), Y = y => f(AY + y);
const s2l = v => v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4, l2s = v => v <= .0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - .055;
const rgb = h => [1, 3, 5].map(i => s2l(parseInt(h.slice(i, i + 2), 16) / 255)), hex = c => '#' + c.map(v => Math.round(Math.max(0, Math.min(1, l2s(Math.max(0, Math.min(1, v))))) * 255).toString(16).padStart(2, '0')).join('');
const lum = h => { const c = rgb(h); return .2126 * c[0] + .7152 * c[1] + .0722 * c[2]; };
const at = (h, L) => { const k = L / Math.max(1e-6, lum(h)); return hex(rgb(h).map(v => v * k)); };          // a colour at a luminance, inside its hue
const INK = '#F4F7FB', ICE = '#C9E2FF', RED = '#FF2D3A', AMB = '#FFB020';
const rx = r => X0 + (X1 - X0) * (Math.exp(KX * r) - 1) / (Math.exp(KX) - 1), ray = (x, t) => [x * t, VPY + (LINE - VPY) * t];
const CP = !!st.compact; let nd = '', n = '', g = ''; const TX = [];
const T = (s, x, y, cap, o = {}) => { const em = cap / (o.capk || .70); if (!o.glow) TX.push({ s: String(s), x: +f(x), y: +f(y), em: +f(em), w: o.w || 600, a: o.a || 'middle', c: o.c || INK, ls: o.ls || 0, slant: o.slant || 0, rot: o.rot || 0 }); return `<!--T--><text transform="translate(${X(o.slant && !o.glow ? x - cap / 2 * Math.tan(o.slant * Math.PI / 180) : x)} ${Y(y)})${o.rot ? ` rotate(${o.rot} 0 ${f(-cap / 2)})` : ''}${o.slant ? ` skewX(${-o.slant})` : ''}" font-family="${o.font || 'Saira'}" font-weight="${o.w || 600}" font-size="${f(em)}" text-anchor="${o.a || 'middle'}" fill="${o.c || INK}"${o.ls ? ` letter-spacing="${o.ls}"` : ''}>${s}</text>`; };
const blur = (id, s) => `<filter id="${id}" x="-100%" y="-100%" width="300%" height="300%"><feGaussianBlur stdDeviation="${s}"/></filter>`, GD = blur('b2', 2) + blur('b3', 3) + blur('b6', 6) + blur('b12', 12);
const glow = (el, id, op) => { g += `<g filter="url(#${id})" opacity="${op}">${el}</g>`; };
// ---- the scale: cut into the header, numbered from this car's limiter
const on = r => r <= st.rpm, all = st.shift_on, hx = rx(st.rpm / LIM), step = LIM > 14500 ? 2000 : 1000;
const nOn = all ? .92 : st.q < .75 ? .196 : Math.min(.55, st.T * 2.4 + .05), nOff = .196;
for (let r = 500; r < LIM - 60; r += 500) { if (CP || r % step === 0) continue; const x = rx(r / LIM); n += `<rect x="${X(x - 1)}" y="${Y(LINE + 2)}" width="2" height="7" fill="${at(ICE, all ? .6 : on(r) ? .16 : .05)}"/>`; }
for (let r = step; r <= LIM - 60; r += step) { const x = rx(r / LIM), L = all || on(r) ? nOn : nOff, red = r > SHIFT; if (!CP) n += T(String(r / 1000), x, LINE + 45, 28.5, { slant: 12, w: 800, c: at(red ? RED : INK, red ? Math.min(L, .2) : L) }); n += `<rect x="${X(x - (CP ? 2 : 1.5))}" y="${Y(LINE + 1)}" width="${CP ? 4 : 3}" height="${CP ? 16 : 11}" fill="${at(INK, all ? .9 : on(r) ? .19 : .09)}"/>`; }
// ---- the head of the light: a short marker on the scale line; the beam in the haze is the mixer's
if (!all && st.rpm > 0) { const c = st.q >= .93 ? RED : AMB, L = st.q >= .93 ? .21 : st.q < .75 ? .20 : .34, r = `<rect x="${X(hx - 2)}" y="${Y(LINE - 2)}" width="4" height="15" rx="1.2" fill="`; n += r + at(c, L) + '"/>'; glow(r + at(c, L * .8) + '"/>', 'b6', .9); }
// ---- the gears beside this one, in their crescents
const nc = CP ? 43 : 34, ny = CP ? -51 : -56, nx = CP ? 190 : 193; if (st.prev) n += T(st.prev, -nx, ny, nc, { w: 700, c: at(INK, CP ? .60 : .48) });
if (st.next) { if (all) { n += T(st.next, nx, ny, nc, { w: 700, c: at(INK, .9) }); glow(T(st.next, nx, ny, nc, { w: 700, c: at(INK, .5), glow: 1 }), 'b3', .6); } else n += T(st.next, nx, ny, nc, { w: 700, c: at(INK, CP ? .60 : .48) }); }      // steady from the shift on: no digit flashes
// ---- the limiter's strobe: the tips of the two blades go white-hot, dark until the limiter (the only thing that flashes; the glow is the mixer's)
if (st.lim_on && !st.strobe_off) { const [y0, y1, w0, w1, end] = CP ? [-173.5, -131, 2.5, 12, 16] : [-171.5, -131.5, .7, 4.2, 16]; for (const s of [-1, 1]) { const L = [], R = []; for (let i = 0; i <= 24; i++) { const u = i / 24, y = y0 + (y1 - y0) * u, x = 318.3 + (y + 170) * .374, d = y1 - y, w = (w0 + (w1 - w0) * u) / 2 * (d < end ? Math.sqrt(Math.max(d, 0) / end) : 1); L.push([s * (x - w), y]); R.unshift([s * (x + w), y]); }
  n += `<path d="M${[...L, ...R].map(q => `${X(q[0])} ${Y(q[1])}`).join(' L')} Z" fill="#FFFFFF"/>`; } }
// ---- speed
const w3 = 41; if (CP) n += T(st.speed, 0, 209, 87, { w: 700 }); else { n += T(st.speed, 0, 184, 62); n += T('mph', 3 * w3 / 2 + 26, 184, 22, { a: 'start', w: 700, c: at(INK, .196) }); }
// ---- brake and power in the ledge's channel
{ const P = CP ? PATHS.pipe.filter(p => Math.abs(p[0]) <= 540) : PATHS.pipe, m = Math.floor(P.length / 2), run = (k, side) => { const e = Math.max(1, Math.round((P.length - 1 - m) * .93 * k)); return P.filter((_, i) => side > 0 ? i >= m + 4 && i <= m + e : i <= m - 4 && i >= m - e); }, d = q => 'M' + q.map(p => `${X(p[0])} ${Y(p[1])}`).join(' L');
  for (const [k, side, c, L] of [[st.power, 1, AMB, .50], [st.brake, -1, RED, .21]]) if (k > .01) { const q = run(k, side); if (q.length > 1) { n += `<path d="${d(q)}" fill="none" stroke="${at(c, L)}" stroke-width="4.6" stroke-linecap="round"/><path d="${d(q)}" fill="none" stroke="${at(c === RED ? '#FF7A80' : '#FFE0A0', Math.min(1, L * 1.5))}" stroke-width="1.6" stroke-linecap="round"/>`; glow(`<path d="${d(q)}" fill="none" stroke="${at(c, L * .8)}" stroke-width="6"/>`, 'b6', .8); } }
  const [zx, zy] = P[m]; n += `<path d="M${X(zx)} ${Y(zy - 6)} l5 9 h-10 Z" fill="${at(INK, .196)}"/>`;
  if (!CP) n += T('BRAKE', -610, 194, 19, { w: 800, c: at(INK, st.brake > .01 ? .6 : .196), ls: 1.2, rot: -9 }) + T('POWER', 610, 194, 19, { w: 800, c: at(AMB, st.power > .01 ? .5 : .196), ls: 1.2, rot: 9 }); }
// ---- left: boost over its peak; the light in the two glass rods is boost against the peak
if (!CP) { const cx = -505, yr = -94, fr = Math.max(0, Math.min(1, st.boost_f ?? 0)); n += T(st.boost, cx, -118, 36, { w: 500 }) + T('psi', cx, -86, 24, { w: 800, c: at(INK, .196) });
  for (const s of [-1, 1]) if (fr > .01) { const x0 = cx + s * 40, x1 = cx + s * (40 + 62 * fr); n += `<path d="M${X(x0)} ${Y(yr)} L${X(x1)} ${Y(yr)}" stroke="${at(AMB, .5)}" stroke-width="3.6" stroke-linecap="round" fill="none"/><path d="M${X(x0)} ${Y(yr)} L${X(x1)} ${Y(yr)}" stroke="${at('#FFE0A0', .8)}" stroke-width="1.3" stroke-linecap="round" fill="none"/>`; glow(`<path d="M${X(x0)} ${Y(yr)} L${X(x1)} ${Y(yr)}" stroke="${at(AMB, .5)}" stroke-width="6" stroke-linecap="round" fill="none"/>`, 'b6', .9); }
  n += T(st.peak, cx, -37, 28, { w: 500, c: at(INK, .62) }) + T('PEAK', cx, -8, 19, { w: 700, c: at(INK, .196), ls: 1.2 }); }
// ---- right: G, the block that faces the load is lit
if (!CP) { const cx = 505, cy = -84; n += T(st.g, cx, cy + 8, 38, { w: 500 }) + T('G', cx, cy + 41, 20, { w: 700, c: at(INK, .196) });
  const gap = 62, sep = 5, ns = 9, span = (360 - gap - sep * (ns - 1)) / ns; for (const [i, lv] of st.ring || []) { const a0 = 270 - gap / 2 - i * (span + sep), a1 = a0 - span, p = (r, a) => `${X(cx + r * Math.cos(a * Math.PI / 180))} ${Y(cy - r * Math.sin(a * Math.PI / 180))}`, d = `M${p(94.5, a0 - .8)} A94.5 94.5 0 0 1 ${p(94.5, a1 + .8)} L${p(81.5, a1 + 1)} A81.5 81.5 0 0 0 ${p(81.5, a0 - 1)} Z`; if (!st.ringplate) n += `<path d="${d}" fill="${at(st.ring_col || ICE, .75 * lv)}"/>`; glow(`<path d="${d}" fill="${at(st.ring_col || ICE, .45 * lv)}"/>`, 'b6', .8); } }
const wrap = (d, b) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="1200 1515 1440 560" width="1440" height="560"><defs>${d}</defs>${b}</svg>`;
fs.writeFileSync(OUT + '_norm.svg', wrap(nd, n)); fs.writeFileSync(OUT + '_glow.svg', wrap(GD, g));
fs.writeFileSync(OUT + '_texts.json', JSON.stringify(TX)); fs.writeFileSync(OUT + '_shapes.svg', wrap('', n.replace(/<!--T--><text[^>]*>[^<]*<\/text>/g, '')));
