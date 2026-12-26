// strobe.mjs: the box that changes between the limiter's lit and dark frame, full layout and compact
import { decode } from './png.mjs';
for (const [name, a, b, x0, y0, w, h] of [['full', 'full_05_limiter.png', 'full_05b_limiter_off.png', 1152, 1467, 1536, 656], ['compact', 'c_full_05_limiter.png', 'c_full_05b_limiter_off.png', 1320, 810, 1200, 540]]) {
  const A = decode(a), B = decode(b); let X0 = 1e9, X1 = -1, Y0 = 1e9, Y1 = -1, n = 0;
  for (let y = y0; y < y0 + h; y++) for (let x = x0; x < x0 + w; x++) { const i = (y * A.w + x) * 4, d = Math.max(Math.abs(A.d[i] - B.d[i]), Math.abs(A.d[i + 1] - B.d[i + 1]), Math.abs(A.d[i + 2] - B.d[i + 2])); if (d > 2) { n++; X0 = Math.min(X0, x); X1 = Math.max(X1, x); Y0 = Math.min(Y0, y); Y1 = Math.max(Y1, y); } }
  console.log(`${name}: changed box ${X1 - X0 + 1} x ${Y1 - Y0 + 1} px at ${X0},${Y0} (${n} px, threshold 2/255)`);
}
