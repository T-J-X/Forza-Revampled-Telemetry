// Thin-ply carbon (Carbon TPT, as in the RM 50-03 split-seconds movement and flange): 30 to 45 micron unidirectional plies, each turned
// 45 degrees on the one below, milled through, so the plies surface as wavy contour bands. This map is the plies of THIS dash's parts:
// along the chapter track they run with the scale, on the main plate they ring the screws and pivots.
// node ply.mjs <view> <outDir> : layout.png (what SDXL restyles, 1440x560 or 1760x400), dir.png (fibre direction, square tile), prev.png
import fs from 'node:fs'; import { writePNG, readPNG } from './png.mjs'; import * as G from './geo2.mjs'; import * as L from './lib.mjs';
const { rad, deg, clamp, ease } = L;
const hash = (i, j, s) => { let h = Math.imul(i, 374761393) ^ Math.imul(j, 668265263) ^ Math.imul(s, 2147483647 ^ 0x5bd1e995); h = Math.imul(h ^ (h >>> 13), 1274126177); h ^= h >>> 16; return (h >>> 0) / 4294967296; };
/** Smooth value noise, -1 to 1. */
export const noise = (x, y, s) => { const i = Math.floor(x), j = Math.floor(y), f = x - i, g = y - j, u = f * f * f * (f * (f * 6 - 15) + 10), v = g * g * g * (g * (g * 6 - 15) + 10); const a = hash(i, j, s), b = hash(i + 1, j, s), c = hash(i, j + 1, s), d = hash(i + 1, j + 1, s); return 2 * (a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v) - 1; };
const fbm = (x, y, s) => noise(x, y, s) + 0.5 * noise(2.03 * x + 7.1, 2.03 * y - 3.7, s + 1);
/** The fibre angles of four plies in turn (degrees, y down): up-right, level, up-left, plumb. */
export const FIBRE = [-45, 0, 45, 90];
/** How deep into the stack the surface lies at a point, in plies (its integer part is the ply on show). */
export function depth(v, x, y) {
  const dy = y - v.piv, r = Math.hypot(x, dy), th = Math.atan2(x, -dy), [ri, ro] = v.track, s = th * 0.5 * (ri + ro);
  if (r > ri - 6 && r < ro + 6) { const q = (r - ri) / (ro - ri); return 40 + 4.2 * q + 2.6 * fbm(s / 170, r / 70, 3) + 0.45 * noise(s / 44, r / 18, 9); }
  const Q = +(process.env.PLY_K || 1.3); let d = 10 + 0.105 * Q * y + 0.036 * Q * x + 3.0 * Q * noise(x / 130, y / 84, 21) + 1.5 * noise(x / 58, y / 40, 22) + 0.35 * noise(x / 33, y / 24, 31);
  if (v.mech) for (const [cx, cy, R] of [[...G.MECH.col.slice(0, 2), 46], [...G.MECH.pivL, 26], [...G.MECH.scr, 28]]) d -= 4.4 * Math.exp(-Math.pow(Math.max(0, Math.hypot(x - cx, y - cy) - 0.55 * R) / (0.5 * R), 2));
  return d;
}
/** The ply at a point: its index mod 4, how far it is to the ply's border (0 to 0.5 plies) and the lie of its fibres' grain (-1 to 1). */
export function ply(v, x, y) {
  let d = depth(v, x, y); const k0 = ((Math.floor(d) % 4) + 4) % 4, a0 = rad(FIBRE[k0]), u0 = x * Math.cos(a0) + y * Math.sin(a0), w0 = -x * Math.sin(a0) + y * Math.cos(a0);
  d += 0.10 * noise(u0 / 7, w0 / 1.3, 41) + 0.05 * noise(u0 / 3, w0 / 0.8, 43); // the border frays along the fibres
  const n = Math.floor(d), k = ((n % 4) + 4) % 4, a = rad(FIBRE[k]), u = x * Math.cos(a) + y * Math.sin(a), w = -x * Math.sin(a) + y * Math.cos(a), f = d - n;
  return { k, a, edge: Math.min(f, 1 - f), grain: 0.65 * noise(u / 26, w / 1.05, 51 + k) + 0.35 * noise(u / 9, w / 0.6, 61 + k), tone: hash(n, 5, 77) };
}
const LUM = [0.86, 0.50, 0.16, 0.36];
export function lum(v, x, y) { const p = ply(v, x, y); return clamp((LUM[p.k] + 0.16 * (p.tone - 0.5)) * (1 + 0.34 * p.grain) - 0.10 * (1 - ease(0, 0.05, p.edge)), 0.02, 1); }
if (process.argv[1].endsWith('ply.mjs')) {
  const [, , view = 'cockpit', out = '.', zoom = '1'] = process.argv, v = G.V[view], [ex, ey, ew, eh] = v.env, z = +zoom; fs.mkdirSync(out, { recursive: true });
  const W = Math.round(ew * z / 8) * 8, H = Math.round(eh * z / 8) * 8, A = 3, px = new Float32Array(W * H * 4), pv = new Float32Array(W * H * 4);
  for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) { let s = 0; for (let a = 0; a < A * A; a++) s += lum(v, ex + (i + (a % A + .5) / A) * ew / W, ey + (j + (Math.floor(a / A) + .5) / A) * eh / H); s /= A * A; const o = (j * W + i) * 4; px[o] = px[o + 1] = px[o + 2] = s; px[o + 3] = 1;
    const x = ex + (i + .5) * ew / W, y = ey + (j + .5) * eh / H, r = Math.hypot(x, y - v.piv), on = (r > v.track[0] && r < v.track[1] && Math.abs(deg(Math.atan2(x, v.piv - y))) < 55) || (v.mech && G.plateField(x, y) > 0); pv[o] = pv[o + 1] = pv[o + 2] = on ? s * 0.8 : 0.05; pv[o + 3] = 1; }
  if (process.argv[5]) { // the maps Blender reads: a square tile of ew px, filled where the view is; the direction is averaged over 4 samples, so ply borders shorten to resin
    const T = 4096, k = ew / T, rows = Math.round(eh / k), D = new Float32Array(T * T * 4), C = new Float32Array(T * T * 4), src = readPNG(process.argv[5]); D.fill(0.5); for (let i = 3; i < C.length; i += 4) { C[i] = 1; D[i] = 1; }
    for (let j = 0; j < rows; j++) for (let i = 0; i < T; i++) { const o = (j * T + i) * 4; let cx = 0, cy = 0; for (const [a, b] of [[.25, .25], [.75, .25], [.25, .75], [.75, .75]]) { const p = ply(v, ex + (i + a) * k, ey + (j + b) * k); cx += Math.cos(p.a) / 4; cy += Math.sin(p.a) / 4; } D[o] = .5 + .5 * cx; D[o + 1] = .5 + .5 * cy;
      const sx = (i + .5) / T * src.W - .5, sy = (j + .5) / rows * src.H - .5, x0 = Math.max(0, Math.min(src.W - 2, Math.floor(sx))), y0 = Math.max(0, Math.min(src.H - 2, Math.floor(sy))), fx = sx - x0, fy = sy - y0, g = (a, b) => src.px[(b * src.W + a) * 4]; const c = (g(x0, y0) * (1 - fx) + g(x0 + 1, y0) * fx) * (1 - fy) + (g(x0, y0 + 1) * (1 - fx) + g(x0 + 1, y0 + 1) * fx) * fy; C[o] = C[o + 1] = C[o + 2] = c; }
    writePNG(`${out}/map_${view}.png`, { W: T, H: T, px: C }, true); writePNG(`${out}/dir_${view}.png`, { W: T, H: T, px: D }, true); console.log('maps', T, rows); process.exit(0); }
  writePNG(`${out}/layout_${view}.png`, { W, H, px }, true); writePNG(`${out}/prev_${view}.png`, { W, H, px: pv }, true); console.log(view, W, H);
}
