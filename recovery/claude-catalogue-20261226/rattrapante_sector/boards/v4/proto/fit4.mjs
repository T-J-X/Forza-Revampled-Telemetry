// Full-layout fit in the five measured binnacles (orch-scrim, FULL-LAYOUT-FITS.md). node fit4.mjs <board dir>
import { readPNG } from './png.mjs';
const B = process.argv[2], S = ['01_idle', '02_mid_cruise', '05_limiter', '06_drift_braking'], CUT = 24 / 255 - 1e-6;
let x0 = 1e9, y0 = 1e9, x1 = -1, y1 = -1;
for (const s of S) { const { W, H, px } = readPNG(`${B}/crop_cockpit_${s}.png`);
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) { const i = (y * W + x) * 4; if (Math.max(px[i], px[i + 1], px[i + 2]) >= CUT) { if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y; } } }
const w = x1 - x0 + 1, h = y1 - y0 + 1;
console.log(`marks ${w} x ${h} (crop ${x0},${y0} to ${x1},${y1}); smallest scale that keeps the floors ${Math.max(72 / 196, 36 / 100).toFixed(3)} (gear cap 196, speed cap 100, no other live figure)`);
for (const [n, ow, oh, m] of [['GT-R R35', 526, 237, 0], ['992 GT3 RS', 777, 266, 24], ['Subaru Legacy', 1265, 388, 24], ['Skyline RS 1983', 2060, 494, 24], ['Alpine A110', 1210, 602, 24]]) {
  const k = Math.min((ow - m) / w, (oh - m) / h, 1); console.log(`${n}: scale ${k.toFixed(3)}, gear ${(196 * k).toFixed(1)} px, speed ${(100 * k).toFixed(1)} px -> ${196 * k >= 72 && 100 * k >= 36 ? 'full layout' : 'compact'}`); }
