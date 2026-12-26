// Puts a compact frame into a car's opening at that car's scale, 1:1 screen px, area-averaged in linear light.
// usage: node place.mjs <compact.png> <gtr|subaru> <out.png>
import { readPng } from './pngin.mjs';
import { savePng } from './png.mjs';
import { sdRR } from './geo_compact.mjs';
const [src, car, out] = process.argv.slice(2);
const CARS = { gtr: { bg: 'D:/FH6/orchestrators/scrim/compact/gtr_box_1to1.png', cx: 801, cy: 480, k: 0.438, view: [160, 90, 1280, 720] }, subaru: { bg: 'D:/FH6/osd/plate-study/backdrops/subaru_legacy.png', cx: 1922.5, cy: 1771, k: 0.674, view: null } };
const c = CARS[car], im = readPng(src), bg = readPng(c.bg); if (process.env.CX) { c.cx = +process.env.CX; c.cy = +process.env.CY; } c.view ??= [Math.round(c.cx - 640), Math.round(c.cy - 390), 1280, 720];
const [vx, vy, vw, vh] = c.view, o = new Float32Array(vw * vh * 3);
for (let y = 0; y < vh; y++) for (let x = 0; x < vw; x++) {
  const X = x + vx, Y = y + vy, q = (Y * bg.w + X) * 3, i = (y * vw + x) * 3, lx = (X + 0.5 - c.cx) / c.k, ly = (Y + 0.5 - c.cy) / c.k, d = -sdRR(lx, ly, 0, 0, 604, 274, 84) * c.k, m = Math.min(1, Math.max(0, d + 0.5));
  let r = 0, g = 0, b = 0; if (m > 0) { const x0 = (X - c.cx) / c.k + 600, x1 = (X + 1 - c.cx) / c.k + 600, y0 = (Y - c.cy) / c.k + 270, y1 = (Y + 1 - c.cy) / c.k + 270; let w = 0;
    for (let v = Math.floor(y0); v < y1; v++) for (let u = Math.floor(x0); u < x1; u++) { const a = (Math.min(u + 1, x1) - Math.max(u, x0)) * (Math.min(v + 1, y1) - Math.max(v, y0)); w += a; if (u < 0 || v < 0 || u >= im.w || v >= im.h) continue; const p = (v * im.w + u) * 3; r += im.lin[p] * a; g += im.lin[p + 1] * a; b += im.lin[p + 2] * a; } r /= w; g /= w; b /= w; }
  o[i] = bg.lin[q] * (1 - m) + r; o[i + 1] = bg.lin[q + 1] * (1 - m) + g; o[i + 2] = bg.lin[q + 2] * (1 - m) + b;
}
savePng(out, vw, vh, o);
