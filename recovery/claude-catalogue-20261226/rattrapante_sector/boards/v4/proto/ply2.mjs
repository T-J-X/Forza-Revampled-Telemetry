// Thin-ply carbon for the main plate, second drawing, after the case of the RM 50-03: broad, flat plies in two dark greys whose borders
// are soft and wander a little; tone only, no lines, no relief. The plies ring the screws and pivots, as the case's do round its screws.
// node ply2.mjs <outDir> [variant json]            : layout.png (what SDXL restyles, 1440x560)
// node ply2.mjs <outDir> <variant json> <restyled> : map_cockpit.png and dir_cockpit.png, the tile Blender reads
import fs from 'node:fs'; import { writePNG, readPNG } from './png.mjs'; import * as G from './geo4.mjs'; import * as L from './lib.mjs'; import { noise } from './ply.mjs';
const { rad, clamp } = L, st = t => { t = clamp(t, 0, 1); return t * t * (3 - 2 * t); };
export const P = { slope: [0.050, 0.018], big: [2.1, 150, 96], mid: [0.7, 64, 46], wob: [0.10, 11, 8], ring: 3.2, soft: 3.0, tone: [0.70, 0.22], vary: 0.10, grain: 0.05, seed: 21 };
/** The plies' fibres in turn. Each step is 45 degrees, so a border never averages two opposite directions to nothing (a dark hairline). */
export const FIBRE = [-45, 0, 45, 0];
const hash = (i, s) => { let h = Math.imul(i, 374761393) ^ Math.imul(s, 668265263); h = Math.imul(h ^ (h >>> 13), 1274126177); h ^= h >>> 16; return (h >>> 0) / 4294967296; };
export function depth(x, y, q = P) {
  let d = 20 + q.slope[0] * y + q.slope[1] * x + q.big[0] * noise(x / q.big[1], y / q.big[2], q.seed) + q.mid[0] * noise(x / q.mid[1], y / q.mid[2], q.seed + 1) + q.wob[0] * noise(x / q.wob[1], y / q.wob[2], q.seed + 2);
  for (const [cx, cy, R] of [[...G.MECH.col.slice(0, 2), 46], [...G.MECH.pivL, 26], [...G.MECH.scr, 28]]) d -= q.ring * Math.exp(-Math.pow(Math.max(0, Math.hypot(x - cx, y - cy) - 0.55 * R) / (0.7 * R), 2));
  return d;
}
/** Tone and fibre angle at a point: the ply's own, crossing to its neighbour's over `soft` px. */
export function ply(x, y, q = P) {
  const d = depth(x, y, q), e = .5, g = Math.max(1e-4, Math.hypot(depth(x + e, y, q) - depth(x - e, y, q), depth(x, y + e, q) - depth(x, y - e, q))), n = Math.floor(d), f = d - n, w = Math.min(.5, q.soft / 2 * g), at = k => { const m = ((k % 4) + 4) % 4; return { t: q.tone[m & 1] + q.vary * (hash(k, 77) - .5), a: FIBRE[m] }; };
  const c = at(n); let o = c, k = 0; if (f < w) { o = at(n - 1); k = .5 - .5 * f / w; } else if (1 - f < w) { o = at(n + 1); k = .5 - .5 * (1 - f) / w; } k = st(k * 1) ; const kk = k; return { tone: c.t + (o.t - c.t) * kk, a: rad(c.a + (o.a - c.a) * kk), width: 1 / g };
}
/** The fibres' own grain: fine streaks along each ply's direction. */
export const lum = (x, y, q = P) => { const p = ply(x, y, q), c = Math.cos(p.a), n = Math.sin(p.a), u = x * c + y * n, w = y * c - x * n; return clamp(p.tone * (1 + q.grain * noise(x / .9, y / .9, 91) + (q.streak || 0) * noise(u / 7, w / .8, 93)), .01, 1); };
if (/ply2\.mjs$/.test(process.argv[1] || '')) {
  const [, , out, vj, src] = process.argv, q = { ...P, ...(vj ? JSON.parse(vj) : {}) }, [ex, ey, ew, eh] = G.V.cockpit.env; fs.mkdirSync(out, { recursive: true });
  if (src) { const T = 4096, k = ew / T, rows = Math.round(eh / k), D = new Float32Array(T * T * 4).fill(.5), C = new Float32Array(T * T * 4), im = readPNG(src); for (let i = 3; i < C.length; i += 4) { C[i] = 1; D[i] = 1; }
    for (let j = 0; j < rows; j++) for (let i = 0; i < T; i++) { const o = (j * T + i) * 4, p = ply(ex + (i + .5) * k, ey + (j + .5) * k, q); D[o] = .5 + .5 * Math.cos(p.a); D[o + 1] = .5 + .5 * Math.sin(p.a);
      const sx = (i + .5) / T * im.W - .5, sy = (j + .5) / rows * im.H - .5, x0 = clamp(Math.floor(sx), 0, im.W - 2), y0 = clamp(Math.floor(sy), 0, im.H - 2), fx = sx - x0, fy = sy - y0, g = (a, b) => im.px[(b * im.W + a) * 4]; C[o] = C[o + 1] = C[o + 2] = (g(x0, y0) * (1 - fx) + g(x0 + 1, y0) * fx) * (1 - fy) + (g(x0, y0 + 1) * (1 - fx) + g(x0 + 1, y0 + 1) * fx) * fy; }
    writePNG(`${out}/map_cockpit.png`, { W: T, H: T, px: C }, true); writePNG(`${out}/dir_cockpit.png`, { W: T, H: T, px: D }, true); console.log('maps', T, rows); process.exit(0); }
  const W = 1440, H = 560, A = 3, px = new Float32Array(W * H * 4), wd = []; for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) { let s = 0; for (let a = 0; a < A * A; a++) s += lum(ex + i + (a % A + .5) / A, ey + j + (Math.floor(a / A) + .5) / A, q); const o = (j * W + i) * 4; px[o] = px[o + 1] = px[o + 2] = s / A / A; px[o + 3] = 1; const x = ex + i + .5, y = ey + j + .5; if ((i & 3) === 0 && (j & 3) === 0 && G.plateField(x, y) > 0) wd.push(ply(x, y, q).width); }
  wd.sort((a, b) => a - b); console.log('ply width on the plate, px: p10', wd[Math.floor(wd.length * .1)].toFixed(1), 'median', wd[wd.length >> 1].toFixed(1), 'p90', wd[Math.floor(wd.length * .9)].toFixed(1)); writePNG(`${out}/layout.png`, { W, H, px }, true);
}
