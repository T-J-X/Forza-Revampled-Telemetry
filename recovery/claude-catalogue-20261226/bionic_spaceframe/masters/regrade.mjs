// Grades a plate master as the recipe does (box_down by a whole factor, then cap_highlights), with an
// extra gain in stops, so exposure, knee and ceiling can be judged without a new render.
// Usage: node regrade.mjs <master.png> <out.png 8-bit> <stops> <knee> <ceiling> [factor 2] [compare.png]
import fs from 'node:fs';
import zlib from 'node:zlib';
export function png(file) {
  const b = fs.readFileSync(file); let p = 8, w = 0, h = 0, ct = 0, bits = 8; const idat = [];
  while (p < b.length) { const len = b.readUInt32BE(p), t = b.toString('ascii', p + 4, p + 8), d = b.subarray(p + 8, p + 8 + len);
    if (t === 'IHDR') { w = d.readUInt32BE(0); h = d.readUInt32BE(4); bits = d[8]; ct = d[9]; } if (t === 'IDAT') idat.push(d); p += 12 + len; }
  const ch = { 6: 4, 2: 3, 4: 2, 0: 1 }[ct], bpp = ch * bits / 8, st = w * bpp, raw = zlib.inflateSync(Buffer.concat(idat)), out = Buffer.alloc(st * h);
  for (let y = 0; y < h; y++) { const f = raw[y * (st + 1)], src = y * (st + 1) + 1, o = y * st;
    for (let x = 0; x < st; x++) { const a = x >= bpp ? out[o + x - bpp] : 0, up = y ? out[o - st + x] : 0, c = x >= bpp && y ? out[o - st + x - bpp] : 0; let v = raw[src + x];
      if (f === 1) v += a; else if (f === 2) v += up; else if (f === 3) v += (a + up) >> 1;
      else if (f === 4) { const q = a + up - c, pa = Math.abs(q - a), pb = Math.abs(q - up), pc = Math.abs(q - c); v += pa <= pb && pa <= pc ? a : pb <= pc ? up : c; }
      out[o + x] = v & 255; } }
  return { w, h, ch, get: bits === 16 ? (x, y, k) => out.readUInt16BE((y * w + x) * bpp + 2 * k) / 65535 : (x, y, k) => out[(y * w + x) * bpp + k] / 255 };
}
const dec = (v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const enc = (v) => (v <= 0.0031308 ? 12.92 * v : 1.055 * Math.max(v, 0) ** (1 / 2.4) - 0.055);
const crcT = Int32Array.from({ length: 256 }, (_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1; return n; });
const crc = (b) => { let c = -1; for (const v of b) c = crcT[(c ^ v) & 255] ^ (c >>> 8); return (c ^ -1) >>> 0; };
export function save(file, w, h, ch, px) {
  const chunk = (t, d) => { const b = Buffer.alloc(12 + d.length); b.writeUInt32BE(d.length, 0); b.write(t, 4, 'ascii'); d.copy(b, 8); b.writeUInt32BE(crc(b.subarray(4, 8 + d.length)), 8 + d.length); return b; };
  const raw = Buffer.alloc((w * ch + 1) * h); for (let y = 0; y < h; y++) px.copy(raw, y * (w * ch + 1) + 1, y * w * ch, (y + 1) * w * ch);
  const ih = Buffer.alloc(13); ih.writeUInt32BE(w, 0); ih.writeUInt32BE(h, 4); ih[8] = 8; ih[9] = ch === 4 ? 6 : 2;
  fs.writeFileSync(file, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ih), chunk('sRGB', Buffer.from([0])), chunk('IDAT', zlib.deflateSync(raw, { level: 6 })), chunk('IEND', Buffer.alloc(0))]));
}
const [src, out, stops, knee, cap, factor = '2', cmp] = process.argv.slice(2);
if (src && out) {
  const im = png(src), k = +factor, gain = 2 ** +stops, K = +knee, C = +cap, w = Math.floor(im.w / k), h = Math.floor(im.h / k), px = Buffer.alloc(w * h * 4);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const acc = [0, 0, 0, 0];
    for (let dy = 0; dy < k; dy++) for (let dx = 0; dx < k; dx++) { const a = im.ch > 3 ? im.get(x * k + dx, y * k + dy, 3) : 1; for (let c = 0; c < 3; c++) acc[c] += dec(im.get(x * k + dx, y * k + dy, c)) * a; acc[3] += a; }
    const inv = acc[3] > 1e-6 ? gain / acc[3] : 0, l = [acc[0] * inv, acc[1] * inv, acc[2] * inv], Y = 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2];
    const s = Y <= K || C <= K ? 1 : (K + (C - K) * (1 - Math.exp(-(Y - K) / (C - K)))) / Y, i = (y * w + x) * 4;
    for (let c = 0; c < 3; c++) px[i + c] = Math.round(255 * Math.min(1, Math.max(0, enc(l[c] * s)))); px[i + 3] = Math.round(255 * acc[3] / (k * k));
  }
  save(out, w, h, 4, px);
  if (cmp) { const o = png(cmp); let worst = 0, n = 0; for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) for (let c = 0; c < 4; c++) { const d = Math.abs(Math.round(o.get(x, y, c) * 255) - px[(y * w + x) * 4 + c]); if (d) n++; worst = Math.max(worst, d); } console.log('against', cmp, 'worst difference', worst, 'values that differ', n, 'of', w * h * 4); }
}
