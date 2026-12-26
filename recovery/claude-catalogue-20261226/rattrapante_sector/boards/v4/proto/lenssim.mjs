// A quick look at the lens frame without Blender: the height field of `lensSetting` under the studio's rect lights. node lenssim.mjs <out.png> [profile ...]
import { writePNG } from './png.mjs'; import { RIGS } from './lib.mjs'; import * as G from './geo2.mjs'; const rad = d => d * Math.PI / 180, OUT = process.argv[2], SPAN = 1440, T = [0, -40, 0], PIV = 640, v = G.VIEWS ? G.VIEWS.cockpit : G.V.cockpit;
const f = G.lensField(v), W = 14;
/** Section families: d = distance from the nearest edge (0..7), inside = true towards the crystal. */
const P = {
  old: (d, ins) => d < 1.2 ? [ins ? 2.5 : 5.2 - (1.2 - d) * .6, 1] : [5.6 + 4.2 * Math.sqrt(Math.max(0, 1 - .86 * Math.max(0, 1 - (d - 1.2) / 5.8) ** 2)), 1],
  now: d => d < 2 ? [4.1 - (2 - d) * .55, 1] : d < 2.5 ? [3, 3] : [5.8 - 1.25 * Math.max(0, 1 - (d - 2.5) / 4.5) ** 2, 0],
  // the same with the crown rolled further over, so its shoulders reach the strips
  roll: d => d < 2 ? [4.1 - (2 - d) * .62, 1] : d < 2.5 ? [3, 3] : [6.6 - 2.1 * Math.max(0, 1 - (d - 2.5) / 4.5) ** 2, 0],
  // a flat land that leans to the crystal: a picture frame, one face, one light
  frame: (d, ins, q) => q < 1.8 ? [4.4 - (1.8 - q) * .62, 1] : q < 2.3 ? [3.4, 3] : q < 10.4 ? [6.8 - (q - 2.3) * .34 - .012 * (q - 2.3) ** 2, 0] : q < 10.9 ? [2.6, 3] : [3.0 - (14 - q) * -.0 - (q - 10.9) * .60, 1],
};
P.frame2 = (d, ins, q) => d < 1.8 ? [(ins ? 4.4 : 2.4) - (1.8 - d) * .6, 1] : d < 2.3 ? [ins ? 3.4 : 1.4, 3] : [6.8 - (q - 2.3) * .34 - .012 * (q - 2.3) ** 2, 0];
const MAT = { 0: [.62, .27, .7], 1: [.83, .12, 0], 3: [0, .5, 0] };
const lamps = key => RIGS.studio.map(l => Array.isArray(l[1]) ? null : l).filter(Boolean).map(([n, da, el, dist, w, h, pow]) => { const a = rad(key + da), e = rad(el), d = dist * SPAN, dir = [Math.cos(a) * Math.cos(e), Math.sin(a) * Math.cos(e), Math.sin(e)], c = [T[0] + dir[0] * d, T[1] + dir[1] * d, dir[2] * d], nn = dir.map(q => -q), u = [-Math.sin(a), Math.cos(a), 0], vv = [nn[1] * u[2] - nn[2] * u[1], nn[2] * u[0] - nn[0] * u[2], nn[0] * u[1] - nn[1] * u[0]]; return { c, n: nn, u, v: vv, w: w * SPAN / 2, h: h * SPAN / 2, L: pow * 10 * dist * dist / (Math.PI * w * h) / 8 }; });
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], halton = (i, b) => { let q = 1, r = 0; while (i > 0) { q /= b; r += q * (i % b); i = Math.floor(i / b); } return r; }, NS = 64, H = Array.from({ length: NS }, (_, i) => [halton(i + 1, 2), halton(i + 1, 3)]);
function look(Pt, n, t, m, ls, rot) { const [col, rough, an] = MAT[m]; if (!col) return 0; const k0 = dot(t, n), tt0 = t.map((q, i) => q - n[i] * k0), tl = Math.hypot(...tt0), tv = tt0.map(q => q / tl), b = [n[1] * tv[2] - n[2] * tv[1], n[2] * tv[0] - n[0] * tv[2], n[0] * tv[1] - n[1] * tv[0]], asp = Math.sqrt(1 - .9 * an), at = rough * rough * asp, ab = rough * rough / asp; let s = 0, k = 0;
  for (const [u, v0] of H) { const vv = (v0 + rot) % 1, ph = 2 * Math.PI * vv, r = Math.sqrt(u / (1 - u)), hx = at * r * Math.cos(ph), hy = ab * r * Math.sin(ph), l = 1 / Math.hypot(hx, hy, 1), h = [0, 1, 2].map(i => (tv[i] * hx + b[i] * hy + n[i]) * l); if (h[2] <= 0) continue; const w = 2 * h[2], d = [w * h[0], w * h[1], w * h[2] - 1]; k++; if (d[2] <= 0 || dot(d, n) <= 0) continue;
    for (const q of ls) { const den = dot(d, q.n); if (den >= 0) continue; const D = [q.c[0] - Pt[0], q.c[1] - Pt[1], q.c[2] - Pt[2]], tt = dot(D, q.n) / den; if (tt <= 0) continue; const X = [Pt[0] + d[0] * tt - q.c[0], Pt[1] + d[1] * tt - q.c[1], Pt[2] + d[2] * tt - q.c[2]]; if (Math.abs(dot(X, q.u)) < q.w && Math.abs(dot(X, q.v)) < q.h) s += q.L; } s += .05 / 8; }
  return k ? col * s / k : 0; }
const S = 2, X0 = -186, Y0 = -756, FW = 372, FH = 288, pick = process.argv.slice(3), names = pick.length ? pick : ['old', 'now', 'roll', 'frame'], keys = [-135, -160, -110];
const enc = q => q <= .0031308 ? q * 12.92 : 1.055 * q ** (1 / 2.4) - .055, soft = Y => { const y = Y * 2.2; return y > .2 ? .2 + (y - .2) / (1 + 1.818 * (y - .2) + 2.727 * (y - .2) * .6) : y; };
const out = new Float32Array(FW * S * keys.length * FH * S * names.length * 4), OW = FW * S * keys.length; for (let i = 3; i < out.length; i += 4) out[i] = 1;
names.forEach((nm, r) => keys.forEach((key, c) => { const ls = lamps(key), hgt = (x, y) => { const i = f(x, y), d = Math.min(i + W / 2, W / 2 - i); return d <= 0 ? null : P[nm](d, i > 0, W / 2 - i); }, all = [];
  for (let j = 0; j < FH * S; j++) for (let i = 0; i < FW * S; i++) { const x = X0 + (i + .5) / S, y = Y0 + (j + .5) / S, a = hgt(x, y); if (!a) continue; const e = .12, diff = (dx, dy) => { const p = hgt(x + dx, y + dy), q = hgt(x - dx, y - dy); if (p && q && p[1] === a[1] && q[1] === a[1]) return (p[0] - q[0]) / (2 * e); if (p && p[1] === a[1]) return (p[0] - a[0]) / e; if (q && q[1] === a[1]) return (a[0] - q[0]) / e; return 0; }, gx = diff(e, 0), gy = diff(0, e), l = Math.hypot(gx, gy, 1), n = [-gx / l, -gy / l, 1 / l];
    const L = soft(look([x, y + PIV, 14 + a[0]], n, [1, 0, 0], a[1], ls, ((i * 7 + j * 13) % 17) / 17)); all.push(L); const o = ((r * FH * S + j) * OW + c * FW * S + i) * 4, q = enc(Math.min(1, L)); out[o] = q; out[o + 1] = q; out[o + 2] = q; }
  all.sort((p, q) => p - q); const g = p => all[Math.floor(p * all.length)].toFixed(3); console.log(nm, key, `p5 ${g(.05)} p25 ${g(.25)} p50 ${g(.5)} p75 ${g(.75)} p95 ${g(.95)}`); }));
writePNG(OUT, { W: OW, H: FH * S * names.length, px: out }, true);
