// FG3 and FG4: node faces.mjs <pictures dir> <cockpit|hood> [--k0]: the lit share of the plate, and p5 / p50 / p95 / max of each large face, on every key
import fs from 'node:fs'; import { readPNG } from './png.mjs'; import * as G from './geo4.mjs';
const [, , dir, tag] = process.argv, v = G.V[tag], [ex, ey] = v.env, lin = c => c <= .04045 ? c / 12.92 : ((c + .055) / 1.055) ** 2.4, D = 180 / Math.PI;
const keys = process.argv.includes('--k0') ? 1 : 3;
const ring = (r0, r1, a0, a1) => (x, y) => { const r = Math.hypot(x, y - v.piv), a = Math.atan2(x, -(y - v.piv)) * D; return r > r0 && r < r1 && a > a0 && a < a1; };
const [ro, rw] = v.rail, [t0, t1] = v.track, F = { 'rail, left': ring(ro - rw + 3, ro - 3, -52, -8), 'rail, top': ring(ro - rw + 3, ro - 3, -8, 8), 'rail, right': ring(ro - rw + 3, ro - 3, 8, 52), 'track, scale': ring(t0 + 3, t1 - 3, -52, -2), 'track, red sector': ring(t0 + 3, t1 - 3, 1, 19), 'track, rest': ring(t0 + 3, t1 - 3, 22, 53), 'shift counter': (x, y) => Math.hypot(x - v.count[0], y - v.count[1]) < 50 };
if (v.mech) Object.assign(F, { 'main plate, carbon': ring(492, 543, -24, 30), 'wheel ring': ring(414, 467, -19, 19) });
const L = im => { const o = new Float32Array(im.W * im.H).fill(-1); for (let i = 0; i < o.length; i++) if (im.px[i * 4 + 3] > .5) o[i] = .2126 * lin(im.px[i * 4]) + .7152 * lin(im.px[i * 4 + 1]) + .0722 * lin(im.px[i * 4 + 2]); return o; };
const row = (n, a) => { a.sort((p, q) => p - q); const q = p => a[Math.min(a.length - 1, Math.floor(p * a.length))] ?? NaN; console.log(`  ${n.padEnd(20)} px ${String(a.length).padStart(6)}  p5 ${q(.05).toFixed(4)}  p50 ${q(.5).toFixed(4)}  p95 ${q(.95).toFixed(3)}  max ${q(1).toFixed(3)}  p95/p5 ${(q(.95) / Math.max(q(.05), 1e-5)).toFixed(1)}`); };
for (let k = 0; k < keys; k++) {
  const im = readPNG(`${dir}/plate_${tag}_k${k}.png`), l = L(im); let cov = 0, lit = 0; for (const x of l) if (x >= 0) { cov++; if (x > .002) lit++; }
  console.log(`k${k}: plate covered ${cov} px, lit ${(100 * lit / cov).toFixed(0)} %`);
  for (const [n, f] of Object.entries(F)) { const a = []; for (let y = 0; y < im.H; y++) for (let x = 0; x < im.W; x++) { const q = l[y * im.W + x]; if (q >= 0 && f(x + ex + .5, y + ey + .5)) a.push(q); } row(n, a); }
  for (const n of [`baton_${tag}`, `hand_${tag}`, `split_${tag}`, `setting_${tag}`, ...(v.mech ? ['wheel_teeth', 'wheel_pins', 'lever_l', 'lever_r', 'arm_l', 'arm_r', 'blade_l', 'blade_r', 'column_wheel', 'column_screw', 'bridge'] : [])]) { const f = `${dir}/${n}_k${k}.png`; if (fs.existsSync(f)) row(n, [...L(readPNG(f))].filter(x => x >= 0)); }
}
