// lists static pixels (identical in every given state) brighter than a cap, grouped in 40 px cells; excludes boxes given as x,y,w,h
import { readPNG } from '../png.mjs';
const [cap, region, ...rest] = process.argv.slice(2); const ex = rest.filter(a => a.startsWith('ex=')).map(a => a.slice(3).split(',').map(Number)); const files = rest.filter(a => !a.startsWith('ex='));
const [rx, ry, rw, rh] = region.split(',').map(Number), imgs = files.map(readPNG), lin = v => v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
const cells = new Map(); let n = 0, tot = 0, lums = [];
for (let y = ry; y < ry + rh; y++) for (let x = rx; x < rx + rw; x++) {
  if (ex.some(([a, b, c, d]) => x >= a && x < a + c && y >= b && y < b + d)) continue;
  const i = (y * 3840 + x) * 4; let same = true; for (const im of imgs.slice(1)) for (let c = 0; c < 3; c++) if (Math.abs(im.px[i + c] - imgs[0].px[i + c]) > 2 / 255) same = false;
  if (!same) continue; const p = imgs[0].px, L = 0.2126 * lin(p[i]) + 0.7152 * lin(p[i + 1]) + 0.0722 * lin(p[i + 2]); if (L < 0.004) continue;
  tot++; lums.push(L); if (L > +cap) { n++; const k = `${Math.floor(x / 40) * 40},${Math.floor(y / 40) * 40}`; const c = cells.get(k) || [0, 0]; c[0]++; c[1] = Math.max(c[1], L); cells.set(k, c); } }
lums.sort((a, b) => a - b);
console.log(`static lit px ${tot}, p95 ${lums[Math.floor(lums.length * 0.95)]?.toFixed(3)}, max ${lums[lums.length - 1]?.toFixed(3)}, over ${cap}: ${n}`);
for (const [k, [c, m]] of [...cells].sort((a, b) => b[1][1] - a[1][1]).slice(0, 25)) console.log(' cell', k, 'px', c, 'max', m.toFixed(3));
