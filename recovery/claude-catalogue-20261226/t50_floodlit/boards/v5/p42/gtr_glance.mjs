import { decode, encode, region, scale, lay } from './png.mjs';
for (const s of process.argv.slice(2)) { const box = region(decode(`c_full_${s}.png`), 1320, 810, 1200, 540), bg = { w: 3840, h: 2160, d: new Uint8Array(3840 * 2160 * 4).fill(0).map((_, i) => i % 4 === 3 ? 255 : 0) }; lay(bg, scale(box, 526 / 1200), 1657, 1500, 35); encode(`c_gtr4k_${s}.png`, bg); }
