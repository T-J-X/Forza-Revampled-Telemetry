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
const nOn = all ? .92 : st.q < .75 ? .196 : Math.min(.55, st.T * 2.4 + .05), nOff = .196, near = Math.round(st.rpm / step) * step, nNear = all ? .92 : st.rpm < step * .55 ? .196 : st.q < .75 ? .48 : .80;
if (!all) { const a = rx(SHIFT / LIM), b = rx(1); n += `<rect x="${X(a)}" y="${Y(LINE + 1)}" width="${f(b - a)}" height="4" fill="${at(RED, .17)}"/><rect x="${X(a - 1.5)}" y="${Y(LINE + 1)}" width="3" height="${CP ? 20 : 17}" fill="${at(RED, .19)}"/>`; }
for (let r = 500; r < LIM - 60; r += 500) { if (CP || r % step === 0) continue; const x = rx(r / LIM); n += `<rect x="${X(x - 1)}" y="${Y(LINE + 2)}" width="2" height="7" fill="${at(ICE, all ? .6 : on(r) ? .16 : .05)}"/>`; }
for (let r = step; r <= LIM - 60; r += step) { const x = rx(r / LIM), L = r === near && r <= SHIFT ? nNear : all || on(r) ? nOn : nOff, red = r > SHIFT; if (!CP) n += T(String(r / 1000), x, LINE + 45, 28.5, { slant: 12, w: 800, c: at(red ? RED : INK, red ? Math.min(L, .2) : L) }); n += `<rect x="${X(x - (CP ? 2 : 1.5))}" y="${Y(LINE + 1)}" width="${CP ? 4 : 3}" height="${CP ? 16 : 11}" fill="${at(INK, all ? .9 : on(r) ? .19 : .09)}"/>`; }
// ---- the head of the light: a short marker on the scale line; the beam in the haze is the mixer's
if (st.rpm > 0) { const c = all ? INK : AMB, L = all ? 1 : st.q < .75 ? .46 : .62, w = CP ? 8 : 6, y0 = LINE - (CP ? 10 : 9), h = CP ? 28 : 23, r = `<path d="M${X(hx - w / 2)} ${Y(y0)} h${w} v${h - 7} l${-w / 2} 7 l${-w / 2} -7 Z" fill="`;
  if (all) n += `<path d="M${X(hx - w / 2 - 3)} ${Y(y0 - 2)} h${w + 6} v${h - 4} l${-w / 2 - 3} 10 l${-w / 2 - 3} -10 Z" fill="#05060A"/>`;      // a dark cut round it, so it stands off the lit ceiling
  n += r + at(c, L) + '"/>'; glow(r + at(c, L * .7) + '"/>', 'b6', all ? .35 : .9); }
// ---- the gears beside this one, in their crescents
const nc = CP ? 43 : 34, ny = CP ? -51 : -56, nx = CP ? 190 : 193; if (st.prev) n += T(st.prev, -nx, ny, nc, { w: 700, c: at(INK, CP ? .60 : .48) });
if (st.next) { if (all) { n += T(st.next, nx, ny, nc, { w: 700, c: at(INK, .9) }); glow(T(st.next, nx, ny, nc, { w: 700, c: at(INK, .5), glow: 1 }), 'b3', .6); } else n += T(st.next, nx, ny, nc, { w: 700, c: at(INK, CP ? .60 : .48) }); }      // steady from the shift on: no digit flashes
// ---- speed
const w3 = 41; if (CP) n += T(st.speed, 0, 209, 87, { w: 700 }); else { n += T(st.speed, 0, st.speed_y || 184, st.speed_cap || 62); n += T('mph', String(st.speed).length * w3 / 2 + 24, st.speed_y || 184, 22, { a: 'start', w: 700, c: at(INK, .196) }); }
// ---- brake and power in the ledge's channel
{ const P = CP ? PATHS.pipe.filter(p => Math.abs(p[0]) <= 540) : PATHS.pipe, m = Math.floor(P.length / 2), run = (k, side) => { const e = Math.max(1, Math.round((P.length - 1 - m) * .93 * k)); return P.filter((_, i) => side > 0 ? i >= m + 4 && i <= m + e : i <= m - 4 && i >= m - e); }, d = q => 'M' + q.map(p => `${X(p[0])} ${Y(p[1])}`).join(' L');
  for (const side of [-1, 1]) n += `<path d="${d(run(1, side))}" fill="none" stroke="${at(ICE, .030)}" stroke-width="4.2"/>`;
  for (const [k, side, c, L] of [[st.power, 1, AMB, .50], [st.brake, -1, RED, .21]]) if (k > .01) { const q = run(k, side); if (q.length > 1) { n += `<path d="${d(q)}" fill="none" stroke="${at(c, L)}" stroke-width="4.6" stroke-linecap="round"/><path d="${d(q)}" fill="none" stroke="${at(c === RED ? '#FF7A80' : '#FFE0A0', Math.min(1, L * 1.5))}" stroke-width="1.6" stroke-linecap="round"/>`; glow(`<path d="${d(q)}" fill="none" stroke="${at(c, L * .8)}" stroke-width="6"/>`, 'b6', .8); } }
  for (const side of [-1, 1]) { const q = run(1, side); n += ''; for (const u of [.25, .5, .75]) { const e = Math.max(1, Math.round((P.length - 1 - m) * .93 * u)), i = side > 0 ? m + e : m - e, a = P[i - 1], b = P[i + 1], tx = b[0] - a[0], ty = b[1] - a[1], l = Math.hypot(tx, ty), ux = tx / l, uy = ty / l, sx = -uy * 5.5 + side * ux * 2.6, sy = ux * 5.5 + side * uy * 2.6; n += `<path d="M${X(P[i][0] - sx)} ${Y(P[i][1] - sy)} L${X(P[i][0] + sx)} ${Y(P[i][1] + sy)}" stroke="#000000" stroke-width="3" fill="none"/>`; } }
  const [zx, zy] = P[m]; n += `<path d="M${X(zx)} ${Y(zy - 6)} l5 9 h-10 Z" fill="${at(INK, .196)}"/>`;
  if (!CP) n += T('BRAKE', -610, 194, 19, { w: 800, c: st.brake > .01 ? at('#FF6A72', .42) : at(INK, .196), ls: 1.2, rot: -9 }) + T('POWER', 610, 194, 19, { w: 800, c: st.power > .01 ? at(AMB, .5) : at(INK, .196), ls: 1.2, rot: 9 }); }
// ---- left: boost over its peak; the light in the two glass rods is boost against the peak
if (!CP) { const cx = -505, yr = -94, fr = Math.max(0, Math.min(1, st.boost_f ?? 0)), RI = st.rod_in || 0, r0 = RI ? RI + 4 : 40, rl = st.rod_len || 62, rw = st.rod_w || 3.6;
  if (RI) { n += T(st.boost, cx + 24, -122, 36, { w: 500, a: 'end' }) + T('psi', cx + 32, -122, 18, { w: 700, a: 'start', c: at(INK, .196) }) + T('BOOST', cx, -84.5, 19, { w: 800, c: at(INK, .196), ls: .6 }); }
  else n += T(st.boost, cx, -118, 36, { w: 500 }) + T('psi', cx, -86, 24, { w: 800, c: at(INK, .196) });
  for (const s of [-1, 1]) if (fr > .01) { const x0 = cx + s * r0, x1 = cx + s * (r0 + rl * fr); n += `<path d="M${X(x0)} ${Y(yr)} L${X(x1)} ${Y(yr)}" stroke="${at(AMB, .5)}" stroke-width="${rw}" stroke-linecap="round" fill="none"/><path d="M${X(x0)} ${Y(yr)} L${X(x1)} ${Y(yr)}" stroke="${at('#FFE0A0', .8)}" stroke-width="1.3" stroke-linecap="round" fill="none"/>`; glow(`<path d="M${X(x0)} ${Y(yr)} L${X(x1)} ${Y(yr)}" stroke="${at(AMB, .5)}" stroke-width="6" stroke-linecap="round" fill="none"/>`, 'b6', .9); }
  if (RI) n += T('PEAK', cx - 8, -46, 18, { w: 700, a: 'end', c: at(INK, .196), ls: .8 }) + T(st.peak, cx + 2, -46, 24, { w: 500, a: 'start', c: at(INK, .40) });
  else n += T(st.peak, cx, -37, 28, { w: 500, c: at(INK, .62) }) + T('PEAK', cx, -8, 19, { w: 700, c: at(INK, .196), ls: 1.2 }); }
// ---- right: G, the block that faces the load is lit
if (!CP) { const [cx, cy, RO, RB] = st.ring_geo || [505, -84, 94.5, 81.5]; n += T(st.g, cx, cy + 8, 38, { w: 500 }) + T('G', cx, cy + 41, 20, { w: 700, c: at(INK, .196) });
  const gap = 62, sep = 5, ns = 9, span = (360 - gap - sep * (ns - 1)) / ns; for (const [i, lv] of st.ring || []) { const a0 = 270 - gap / 2 - i * (span + sep), a1 = a0 - span, p = (r, a) => `${X(cx + r * Math.cos(a * Math.PI / 180))} ${Y(cy - r * Math.sin(a * Math.PI / 180))}`, d = `M${p(RO, a0 - .8)} A${RO} ${RO} 0 0 1 ${p(RO, a1 + .8)} L${p(RB, a1 + 1)} A${RB} ${RB} 0 0 0 ${p(RB, a0 - 1)} Z`; if (!st.ringplate) n += `<path d="${d}" fill="${at(st.ring_col || ICE, .75 * lv)}"/>`; glow(`<path d="${d}" fill="${at(st.ring_col || ICE, .45 * lv)}"/>`, 'b6', .8); } }
// ---- the ring's nine inner lines, even all the way round, as on the real screen
if (!CP && st.ring_line) { const [cx, cy] = st.ring_geo, r = st.ring_line, sp = (360 - 62 - 5 * 8) / 9; for (let i = 0; i < 9; i++) { const a0 = 270 - 31 - i * (sp + 5) - 1, a1 = a0 - sp + 2, p = a => `${X(cx + r * Math.cos(a * Math.PI / 180))} ${Y(cy - r * Math.sin(a * Math.PI / 180))}`; n += `<path d="M${p(a0)} A${r} ${r} 0 0 1 ${p(a1)}" fill="none" stroke="${at(st.lim_on ? '#FF8A90' : ICE, .19)}" stroke-width="1.6"/>`; } }
const wrap = (d, b) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="1200 1515 1440 560" width="1440" height="560"><defs>${d}</defs>${b}</svg>`;
fs.writeFileSync(OUT + '_norm.svg', wrap(nd, n)); fs.writeFileSync(OUT + '_glow.svg', wrap(GD, g));
fs.writeFileSync(OUT + '_texts.json', JSON.stringify(TX)); fs.writeFileSync(OUT + '_shapes.svg', wrap('', n.replace(/<!--T--><text[^>]*>[^<]*<\/text>/g, '')));
