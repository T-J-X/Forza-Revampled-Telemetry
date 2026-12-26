// Measures a casting plate (straight alpha, sRGB, 8 or 16 bit): luminance over the covered pixels, the
// top bins, named faces, and the brick bond line with the red check Lead · Design set on 2026-12-22.
// Usage: node measure_plate.mjs <plate.png> [...more]   (1440 x 560 px, or a whole multiple of it)
import fs from 'node:fs';
import zlib from 'node:zlib';

const ORIGIN = [-720, -320];
// Local px round the anchor (x, y, w, h), chosen on flat faces clear of edges, lamps and bolts.
const FACES = {
  'beam, left third': [-520, -302, 340, 8],
  'beam, middle': [-160, -308, 320, 7],
  'beam, right third': [180, -302, 340, 8],
  'left pad, under the plate': [-540, 218, 140, 6],
  'right pad, under the plate': [400, 218, 140, 6],
  'hub ring, left': [-182, -30, 10, 60],
  'hub ring, right': [172, -30, 10, 60],
  'left module band, top': [-450, -122, 120, 8],
  'right module band, top': [330, -122, 120, 8],
};

function png(file) {
  const b = fs.readFileSync(file);
  let p = 8, w = 0, h = 0, ct = 0, bits = 8;
  const idat = [];
  while (p < b.length) {
    const len = b.readUInt32BE(p), t = b.toString('ascii', p + 4, p + 8), d = b.subarray(p + 8, p + 8 + len);
    if (t === 'IHDR') { w = d.readUInt32BE(0); h = d.readUInt32BE(4); bits = d[8]; ct = d[9]; }
    if (t === 'IDAT') idat.push(d);
    p += 12 + len;
  }
  const ch = { 6: 4, 2: 3, 4: 2, 0: 1 }[ct], bpp = ch * bits / 8, st = w * bpp;
  const raw = zlib.inflateSync(Buffer.concat(idat)), out = Buffer.alloc(st * h);
  for (let y = 0; y < h; y++) {
    const f = raw[y * (st + 1)], src = y * (st + 1) + 1, o = y * st;
    for (let x = 0; x < st; x++) {
      const a = x >= bpp ? out[o + x - bpp] : 0, up = y ? out[o - st + x] : 0, c = x >= bpp && y ? out[o - st + x - bpp] : 0;
      let v = raw[src + x];
      if (f === 1) v += a; else if (f === 2) v += up; else if (f === 3) v += (a + up) >> 1;
      else if (f === 4) { const q = a + up - c, pa = Math.abs(q - a), pb = Math.abs(q - up), pc = Math.abs(q - c); v += pa <= pb && pa <= pc ? a : pb <= pc ? up : c; }
      out[o + x] = v & 255;
    }
  }
  const px = (i, k) => (bits === 16 ? out.readUInt16BE((i * ch + k) * 2) / 65535 : out[i * ch + k] / 255);
  return { w, h, ch, px };
}
const lin = (v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const q = (a, f) => (a.length ? a[Math.min(a.length - 1, Math.floor(f * a.length))] : 0);
const f3 = (v) => v.toFixed(4);

for (const file of process.argv.slice(2)) {
  const im = png(file), k = im.w / 1440;
  const lum = new Float32Array(im.w * im.h), covered = [];
  let red = 0, brick = [], shown = 0;
  for (let i = 0; i < im.w * im.h; i++) {
    const a = im.ch === 4 ? im.px(i, 3) : 1;
    if (a < 0.5) { lum[i] = -1; continue; }
    // What the screen shows over black: straight colour times its alpha.
    const [r, g, b] = [0, 1, 2].map((c) => lin(im.px(i, c)) * a);
    const l = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    lum[i] = l; covered.push(l); shown++;
    const [R, G] = [im.px(i, 0) * 255, im.px(i, 1) * 255];
    if (R > 150 && R > 1.8 * G) red++;
    if (r > 2.2 * g && r > 2.2 * b && l > 0.002) brick.push([l, i % im.w, Math.floor(i / im.w)]);
  }
  covered.sort((a, b) => a - b);
  const share = (t) => ((covered.filter((v) => v > t).length / shown) * 100).toFixed(2);
  console.log(`\n${file}\n  ${im.w} x ${im.h}, scale ${k}, covered ${((shown / (im.w * im.h)) * 100).toFixed(1)} %`);
  console.log(`  p5 ${f3(q(covered, 0.05))}  p50 ${f3(q(covered, 0.5))}  p75 ${f3(q(covered, 0.75))}  p95 ${f3(q(covered, 0.95))}  p99 ${f3(q(covered, 0.99))}  max ${f3(covered.at(-1) ?? 0)}`);
  console.log(`  lit (> .002) ${share(0.002)} %   over .20 ${share(0.2)} %   over .30 ${share(0.3)} %   over .35 ${share(0.35)} %`);
  const bins = [0.12, 0.16, 0.2, 0.22, 0.24, 0.26, 0.28, 0.29, 0.3, 0.305, 0.35, 1.01];
  console.log('  top bins (%): ' + bins.slice(0, -1).map((lo, n) => `${lo}-${bins[n + 1]}: ${((covered.filter((v) => v >= lo && v < bins[n + 1]).length / shown) * 100).toFixed(3)}`).join('  '));
  for (const [name, [x, y, w, h]] of Object.entries(FACES)) {
    const v = [];
    for (let j = Math.round((y - ORIGIN[1]) * k); j < (y - ORIGIN[1] + h) * k; j++) for (let i = Math.round((x - ORIGIN[0]) * k); i < (x - ORIGIN[0] + w) * k; i++) { const l = lum[j * im.w + i]; if (l >= 0) v.push(l); }
    v.sort((a, b) => a - b);
    const [p5, p95] = [q(v, 0.05), q(v, 0.95)];
    console.log(`  ${name.padEnd(28)} p5 ${f3(p5)}  p50 ${f3(q(v, 0.5))}  p95 ${f3(p95)}  p95/p5 ${(p95 / Math.max(p5, 1e-5)).toFixed(1)}  (${v.length} px)`);
  }
  brick.sort((a, b) => a[0] - b[0]);
  const spots = {};
  for (const [, x, y] of brick) { const c = `${Math.round((x / k + ORIGIN[0]) / 20) * 20},${Math.round((y / k + ORIGIN[1]) / 20) * 20}`; spots[c] = (spots[c] ?? 0) + 1; }
  console.log(`  bond line: ${brick.length} px, p50 ${f3(brick.length ? brick[Math.floor(brick.length / 2)][0] : 0)}, max ${f3(brick.at(-1)?.[0] ?? 0)} (limit .05); red-check pixels ${red} (limit 0)`);
  console.log('  at ' + Object.entries(spots).sort((a, b) => b[1] - a[1]).slice(0, 16).map(([c, n]) => `(${c}) ${n}`).join('  '));
}
