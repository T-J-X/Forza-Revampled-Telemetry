// limiter on/off diff: changed px (max channel delta > 12/255), bounding box, red px (WCAG 2.0 red: (R-G-B)*320 > 20 in the changed set), white-hot px
import { readPNG, writePNG } from '../png.mjs';
const [a, b, out] = process.argv.slice(2), A = readPNG(a), B = readPNG(b);
let n = 0, x0 = 1e9, y0 = 1e9, x1 = -1, y1 = -1, red = 0, hot = 0; const map = { W: A.W, H: A.H, px: new Float32Array(A.W * A.H * 4) };
const lin = v => v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
for (let y = 0; y < A.H; y++) for (let x = 0; x < A.W; x++) { const i = (y * A.W + x) * 4; let d = 0; for (let c = 0; c < 3; c++) d = Math.max(d, Math.abs(A.px[i + c] - B.px[i + c]));
  const g = A.px[i] * 0.15; map.px.set([g, g, g, 1], i);
  if (d > 12 / 255) { n++; x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y); map.px.set([1, 0.1, 1, 1], i);
    const [R, G, Bb] = [lin(A.px[i]), lin(A.px[i + 1]), lin(A.px[i + 2])]; if ((R - G - Bb) * 320 > 20 && R / (R + G + Bb) >= 0.8) red++; if (R > 0.8 && G > 0.75 && Bb > 0.6) hot++; } }
console.log(`changed ${n} px; box ${x0},${y0} ${x1 - x0 + 1}x${y1 - y0 + 1}; red (saturated) in on-phase changed px: ${red}; white-hot: ${hot}`);
if (out) { const W = Math.max(200, x1 - x0 + 81), H = Math.max(120, y1 - y0 + 81), cx = Math.max(0, x0 - 40), cy = Math.max(0, y0 - 40), o = { W: W * 4, H: H * 4, px: new Float32Array(W * H * 64) };
  for (let y = 0; y < H * 4; y++) for (let x = 0; x < W * 4; x++) o.px.set(map.px.subarray(((cy + (y >> 2)) * A.W + cx + (x >> 2)) * 4, ((cy + (y >> 2)) * A.W + cx + (x >> 2)) * 4 + 4), (y * W * 4 + x) * 4);
  writePNG(out, o); }
