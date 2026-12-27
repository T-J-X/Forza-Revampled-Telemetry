// Masters to runtime pictures, as the recipe's `Grade::develop`, `box_down`, `silhouette` and `dither` do it.
// node develop.mjs <sprites dir> <out dir> [house|metal] [name,name]   : house = the 0.20 / 0.35 caps; metal = the real-metal terms
import fs from 'node:fs'; import path from 'node:path'; import { readPNG, writePNG } from './png.mjs'; import * as G from './geo4.mjs'; import * as L from './lib.mjs'; import { pictures, stops } from './sprites4.mjs';
const { clamp, ease, deg } = L, lin = v => v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4, enc = v => v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055;
const LUT = new Float32Array(65536); for (let i = 0; i < 65536; i++) LUT[i] = lin(i / 65535); const de = v => LUT[Math.round(clamp(v, 0, 1) * 65535)];
const one = () => [1, 1, 1], GOLD = 1.7, PALE = [.87, .02, .6, [1.076, 1.004, .734]]; /* gold pales as it brightens: on photo 06 its green is 0.45 of its red in the dark facets, 0.61 in the lit ones */
/** A still part's shoulder: gain, knee, then how fast a small spot and an even face near their limits (limit = knee + 1 / k). metal: even 0.42, spots 0.75. */
export const GRADES = { house: { hw: [1, .095, .8, 'glint', 9.4], hands: [3, .45, .95], glass: [1, .02, .05] }, metal: { hw: [2.2, .20, 1 / .55, 'glint', 1 / .42 - 1 / .55], setting: [1.2, .10, 1 / .24, 'glint', 1 / .10 - 1 / .24], /* the gear's frame copies no photo, so it keeps the house caps: even 0.20, spots 0.34 */ hands: [3.4, .50, .95], glass: [1.4, .03, .07] } };
/** The gear's frame lies in the plate too (it shades the carbon), under its own picture: as dark as that one, so no bright edge looks out. */
const underSetting = new Map(), dial = (v, x, y) => { if (!v.mech) return [1, 1, 1]; if (!underSetting.has(v)) underSetting.set(v, G.lensField(v)); const k = Math.abs(underSetting.get(v)(x, y - v.piv)) < 7.5 ? 1.2 / 2.2 : 1; return [k, k, k]; };
const runOut = (v, x, y) => { const k = 1 - ease(226, 240, y); return [k, k, k]; };
export function boxDown(im) { const W = im.W >> 1, H = im.H >> 1, o = new Float32Array(W * H * 4); for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) { let r = 0, g = 0, b = 0, a = 0; for (const [i, j] of [[0, 0], [1, 0], [0, 1], [1, 1]]) { const k = ((2 * y + j) * im.W + 2 * x + i) * 4, w = im.px[k + 3]; r += im.px[k] * w; g += im.px[k + 1] * w; b += im.px[k + 2] * w; a += w; } const k = (y * W + x) * 4; if (a > 1e-6) { o[k] = r / a; o[k + 1] = g / a; o[k + 2] = b / a; } o[k + 3] = a / 4; } return { W, H, px: o }; }
const hash = n => { let x = Math.imul(n, 0x9E3779B9) >>> 0; x ^= x >>> 16; x = Math.imul(x, 0x7FEB352D) >>> 0; x ^= x >>> 15; x = Math.imul(x, 0x846CA68B) >>> 0; x ^= x >>> 16; return (x >>> 0) / 4294967295; };
/** Linear picture to encoded, dithered. */
export function finish(im, seed) { for (let i = 0; i < im.W * im.H; i++) for (let c = 0; c < 3; c++) im.px[i * 4 + c] = clamp(enc(Math.max(0, im.px[i * 4 + c])) + (hash(i * 7 + c * 2 + seed * 91) + hash(i * 7 + c * 2 + 1 + seed * 91) - 1) * .5 / 255, 0, 1); return im; }
function silhouette(im, blur) { const R = Math.ceil(3 * blur), K = []; let T = 0; for (let k = -R; k <= R; k++) { const w = Math.exp(-.5 * (k / blur) ** 2); K.push(w); T += w; } const { W, H } = im; let a = new Float32Array(W * H); for (let i = 0; i < W * H; i++) a[i] = im.px[i * 4 + 3];
  for (const [dx, dy] of [[1, 0], [0, 1]]) { const b = new Float32Array(W * H); for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) { let s = 0; for (let k = -R; k <= R; k++) { const xx = clamp(x + k * dx, 0, W - 1), yy = clamp(y + k * dy, 0, H - 1); s += K[k + R] * a[yy * W + xx]; } b[y * W + x] = s / T; } a = b; }
  const o = new Float32Array(W * H * 4); for (let i = 0; i < W * H; i++) o[i * 4 + 3] = .62 * a[i]; return { W, H, px: o }; }
/** A moving part's shadow: how soft it falls (px). The split hand throws two: a soft one far off on the dial, a sharp one close by on the gold hand. */
const SHADOW = { hand: 1.6, split: 2.3, lever_l: 1.3, lever_r: 1.3, blade_l: 1.0, blade_r: 1.0 }, NEAR = { split: 0.9 }, base = f => f.replace(/_(cockpit|hood|compact)$/, '');
export function develop(p, v, g, src) {
  const b = base(p.file), [gain, knee, cap, glint, k2] = b === 'hand' || b === 'split' ? g.hands : b === 'crystal' ? g.glass : b === 'setting' && g.setting ? g.setting : b === 'baton' || b === 'double' ? [g.hw[0] * GOLD, ...g.hw.slice(1)] : g.hw, tint = b === 'plate' ? dial : b === 'bridge' ? runOut : one;
  const up = process.env.MASTERS_AT_M3 ? 1 : 2 ** (-3 - stops(p)), m = readPNG(src), o = new Float32Array(m.W * m.H * 4); for (let j = 0; j < m.H; j++) for (let i = 0; i < m.W; i++) { const k = (j * m.W + i) * 4, a = m.px[k + 3]; if (a <= 0) continue; const x = p.frame[0] + (i + .5) / 2 + p.origin[0], y = p.frame[1] + (j + .5) / 2 + p.origin[1], t = tint(v, x, y); let r = de(m.px[k]) * up * gain * t[0], gg = de(m.px[k + 1]) * up * gain * t[1], bb = de(m.px[k + 2]) * up * gain * t[2]; const Y = Math.max(r, gg, bb); if (Y > knee && !glint) { const q = (knee + (cap - knee) * (1 - Math.exp(-(Y - knee) / (cap - knee)))) / Y; r *= q; gg *= q; bb *= q; } o[k] = r; o[k + 1] = gg; o[k + 2] = bb; o[k + 3] = a; }
  if (glint) rollOff(o, m.W, m.H, knee, cap, k2);
  // rose gold never shows more green and blue than its polished edge does; the lume keeps its grey. SEAM=1 takes the light off the gold in a flash rendered before the lume lay lower than the gold
  if (b === 'baton' || b === 'double') { const lume = b === 'double' ? v.baton[1] + 2 - 8 : 1e9; for (let j = 0; j < m.H; j++) for (let i = 0; i < m.W; i++) { const k = (j * m.W + i) * 4, r = Math.hypot(p.frame[0] + (i + .5) / 2, p.frame[1] + (j + .5) / 2); if (o[k + 3] <= 0) continue; if (r < lume) neutral(o, k, .53 / .98, .285 / .98); } }
  if (b === 'baton' || b === 'double' || b === 'hand') for (let i = 0; i < o.length; i += 4) { const Y = .2126 * o[i] + .7152 * o[i + 1] + .0722 * o[i + 2], q = clamp(PALE[0] * (Y - PALE[1]), 0, PALE[2]); for (let c = 0; c < 3; c++) o[i + c] += q * (Y * PALE[3][c] - o[i + c]); }
  // the rail mirrors the blue-green window of Blender's room picture low on its right: titanium under white light is never cooler than grey
  if (b === 'plate') for (let j = 0; j < m.H; j++) for (let i = 0; i < m.W; i++) { const k = (j * m.W + i) * 4, r = Math.hypot(p.frame[0] + (i + .5) / 2 + p.origin[0], p.frame[1] + (j + .5) / 2 + p.origin[1] - v.piv); if (r > v.track[0] - 5 && o[k + 3] > 0) neutral(o, k); }
  // the ring itself lies in the plate's picture; this one adds the teeth and the narrow band they stand on
  if (b === 'wheel_teeth') for (let j = 0; j < m.H; j++) for (let i = 0; i < m.W; i++) { const r = Math.hypot(p.frame[0] + (i + .5) / 2, p.frame[1] + (j + .5) / 2); o[(j * m.W + i) * 4 + 3] *= ease(G.MECH.root - 4.5, G.MECH.root - 3, r); }
  return boxDown({ W: m.W, H: m.H, px: o });
}
/** True in the rows inside the double marker's lume: the seam and the gold. */
const underLume = (v, p, j) => -(p.frame[1] + (j + .5) / 2) < v.baton[1] + 2 - 8;
/** Green and blue at most `gs` and `bs` of red, the luminance kept. */
function neutral(o, k, gs = 1, bs = 1) { const Y = .2126 * o[k] + .7152 * o[k + 1] + .0722 * o[k + 2], g = Math.min(o[k + 1], gs * o[k]), b = Math.min(o[k + 2], bs * o[k]), q = .2126 * o[k] + .7152 * g + .0722 * b; if (q <= 0) return; o[k] *= Y / q; o[k + 1] = g * Y / q; o[k + 2] = b * Y / q; }
/** Highlights roll off by how far they outshine the lit metal round them: a broad band or an even edge stays under 0.20, only a
 * small hot spot on it goes on towards 0.35. `E` is the light over the knee, `B` its own weighted mean nearby. */
function rollOff(o, W, H, knee, k1, k2) {
  const n = W * H, E = new Float32Array(n), A = new Float32Array(n), B = new Float32Array(n), S = 4 * 2, R = Math.ceil(2.6 * S), K = []; for (let k = -R; k <= R; k++) K.push(Math.exp(-.5 * (k / S) ** 2));
  const Y = i => .2126 * o[i * 4] + .7152 * o[i * 4 + 1] + .0722 * o[i * 4 + 2]; for (let i = 0; i < n; i++) { const e = Math.max(0, Y(i) - knee), a = o[i * 4 + 3]; E[i] = e; A[i] = e * a; B[i] = e * e * a; }
  const blur = a => { for (const [d, L, M, sx, sy] of [[1, W, H, 1, W], [W, H, W, W, 1]]) { const line = new Float32Array(L); for (let j = 0; j < M; j++) { let any = false; for (let i = 0; i < L; i++) { line[i] = a[j * sy + i * sx]; any ||= line[i] > 0; } if (!any) continue; for (let i = 0; i < L; i++) { let t = 0; for (let k = Math.max(-R, -i); k <= Math.min(R, L - 1 - i); k++) t += K[k + R] * line[i + k]; a[j * sy + i * sx] = t; } } } }; blur(A); blur(B);
  for (let i = 0; i < n; i++) { const e = E[i]; if (e <= 0) continue; const mean = A[i] > 1e-9 ? B[i] / A[i] : e, q = (knee + e / (1 + e * k1 + mean * k2)) / (knee + e); o[i * 4] *= q; o[i * 4 + 1] *= q; o[i * 4 + 2] *= q; }
  for (let i = 0; i < n; i++) { const m = Math.max(o[i * 4], o[i * 4 + 1], o[i * 4 + 2]); if (m <= .75) continue; const q = (.75 + .25 * (1 - Math.exp(-(m - .75) / .25))) / m; for (let c = 0; c < 3; c++) o[i * 4 + c] *= q; } // no channel clips, so gold stays gold
}
/** A lit track is brightest along its middle and falls off to its borders, as lacquer lit from below does: black, as opaque as the light is held back there. */
export function trackShade(v) {
  const [ri, ro] = v.track, x0 = -260, w = 690, y0 = Math.floor(v.piv - ro - 4), h = Math.ceil(v.piv - ri * Math.cos(L.rad(24)) + 6) - y0, o = new Float32Array(w * h * 4);
  const S = 2;
  for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) { let s = 0, c = 0; for (let b = 0; b < S; b++) for (let a = 0; a < S; a++) { const x = x0 + i + (a + .5) / S, y = y0 + j + (b + .5) / S, r = Math.hypot(x, y - v.piv), q = (r - ri) / (ro - ri); if (q < -.1 || q > 1.1) continue; const u = 2 * clamp(q, 0, 1) - 1, body = 1 - .55 * Math.pow(Math.abs(u), 2.2); s += body; c++; } if (!c) continue; const e = (j * w + i) * 4; o[e + 3] = (1 - s / c) * (c / (S * S)); }
  return { im: { W: w, H: h, px: o }, frame: [x0, y0, w, h] };
}
if (/[\\/]develop4\.mjs$/.test(process.argv[1] || '')) {
  const [, , S, OUT, terms = 'house', names] = process.argv, only = names && names.split(','); fs.mkdirSync(OUT, { recursive: true }); const g = GRADES[terms];
  for (const v of [G.V.cockpit, G.V.hood]) { G.plyFor(v); for (const p of pictures(v)) { if (only && !only.some(n => p.file.startsWith(n))) continue; const dir = path.join(S, p.file);
    if (p.emission) { const f = path.join(dir, 'emission.png'); if (!fs.existsSync(f)) { console.log('missing', p.file); continue; } const m = readPNG(f), b = base(p.file), names = b === 'lamps' ? ['spill_shift', 'spill_red', 'spill_lens'] : [b === 'inlay' ? 'spill_inlay' : 'spill_lume'];
      names.forEach((nm, c) => { const o = new Float32Array(m.W * m.H * 4); for (let i = 0; i < m.W * m.H; i++) { const q = process.env.SEAM && b === 'inlay' && underLume(v, p, Math.floor(i / m.W)) ? 0 : de(m.px[i * 4 + c]) * m.px[i * 4 + 3]; o.set([q, q, q, 1], i * 4); } const d = boxDown({ W: m.W, H: m.H, px: o }); let mx = 0; for (let i = 0; i < d.W * d.H; i++) mx = Math.max(mx, d.px[i * 4]); writePNG(`${OUT}/${nm}_${v.tag}.png`, finish(d, c), false); console.log(nm, v.tag, `${d.W}x${d.H}`, 'max', mx.toFixed(3)); }); continue; }
    p.keys.forEach((_, i) => { const f = path.join(dir, `beauty_${i}.png`); if (!fs.existsSync(f)) { console.log('missing', p.file, i); return; } const d = develop(p, v, g, f); const Y = []; for (let k = 0; k < d.W * d.H; k++) if (d.px[k * 4 + 3] > .5) { const y = .2126 * d.px[k * 4] + .7152 * d.px[k * 4 + 1] + .0722 * d.px[k * 4 + 2]; if (y > .002) Y.push(y); } Y.sort((a, b) => a - b); const q = f => (Y.length ? Y[Math.floor((Y.length - 1) * f)] : 0).toFixed(3); console.log(p.file, `k${i}`, `${d.W}x${d.H}`, 'p50', q(.5), 'p95', q(.95), 'max', q(1));
      if (i === 0 && SHADOW[base(p.file)]) writePNG(`${OUT}/${p.file}_shadow.png`, silhouette(d, SHADOW[base(p.file)]), false); if (i === 0 && NEAR[base(p.file)]) writePNG(`${OUT}/${p.file}_near.png`, silhouette(d, NEAR[base(p.file)]), false); writePNG(`${OUT}/${p.file}_k${i}.png`, finish(d, i), false); }); }
    const t = trackShade(v); writePNG(`${OUT}/track_shade_${v.tag}.png`, t.im, false); }
}
