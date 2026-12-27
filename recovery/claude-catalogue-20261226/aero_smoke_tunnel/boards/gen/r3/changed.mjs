// usage: node changed.mjs <a.png> <b.png> [step of 255] : the box of every pixel that differs between two frames, and the brightest pixels of each
import { readPng, lum } from './pngin.mjs';
const [A, B, T = 1] = process.argv.slice(2), a = readPng(A), b = readPng(B), e = (v) => (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055) * 255;
let x0 = 1e9, y0 = 1e9, x1 = -1, y1 = -1, n = 0; for (let y = 0; y < a.h; y++) for (let x = 0; x < a.w; x++) { const i = (y * a.w + x) * 3; let d = 0; for (let c = 0; c < 3; c++) if (a.lin[i + c] !== b.lin[i + c]) d = Math.max(d, Math.abs(e(a.lin[i + c]) - e(b.lin[i + c]))); if (d >= T) { n++; x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y); } }
console.log(n ? `changed box ${x1 - x0 + 1} x ${y1 - y0 + 1} px at ${x0},${y0} (${n} px)` : 'no change');
