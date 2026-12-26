// The runtime pictures of the Rust recipe against the board's: node cmp_final.mjs <recipe's pictures> <board's pictures>
import fs from 'node:fs'; import { readPNG } from './png.mjs';
const [, , R, B] = process.argv, lin = v => v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4, names = f => f.replace(/^lever_/, 'arm_');
const have = fs.readdirSync(R).filter(f => f.endsWith('.png')), want = fs.readdirSync(B).filter(f => f.endsWith('.png')); let bad = 0;
for (const b of want) { const r = names(b); if (!have.includes(r)) { console.log('MISSING in the recipe', r); bad++; continue; }
  const p = readPNG(`${R}/${r}`), q = readPNG(`${B}/${b}`); if (p.W !== q.W || p.H !== q.H) { console.log('SIZE', r, `${p.W}x${p.H} board ${q.W}x${q.H}`); bad++; continue; }
  let n = 0, s = 0, big = 0, at = 0, A = [], C = []; for (let i = 0; i < p.W * p.H; i++) { const k = i * 4, a = p.px[k + 3], c = q.px[k + 3]; if (a <= 0 && c <= 0) continue; const Y = (z, al) => al * (.2126 * lin(z[k]) + .7152 * lin(z[k + 1]) + .0722 * lin(z[k + 2])), y = Y(p.px, a), w = Y(q.px, c); n++; A.push(y); C.push(w); const d = Math.abs(y - w); s += d; if (d > big) { big = d; at = i; } }
  A.sort((a, b) => a - b); C.sort((a, b) => a - b); const t = (z, f) => z.length ? z[Math.min(z.length - 1, Math.floor(f * z.length))] : 0; const off = Math.abs(t(A, .5) - t(C, .5)) > .02 || Math.abs(t(A, .95) - t(C, .95)) > .04 || s / Math.max(1, n) > .02; if (off) bad++;
  console.log(`${off ? 'LOOK ' : 'ok   '}${r.padEnd(30)} mean diff ${(s / Math.max(1, n)).toFixed(4)}, worst ${big.toFixed(3)} at ${at % p.W},${Math.floor(at / p.W)}; median ${t(A, .5).toFixed(3)} / ${t(C, .5).toFixed(3)}, p95 ${t(A, .95).toFixed(3)} / ${t(C, .95).toFixed(3)}, max ${t(A, 1).toFixed(3)} / ${t(C, 1).toFixed(3)}`); }
for (const r of have) if (!want.map(names).includes(r)) console.log('only in the recipe', r); console.log(bad, 'to look at of', want.length);
