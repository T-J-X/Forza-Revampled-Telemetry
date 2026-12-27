// Lays a runtime plate and a board state's live layer over black, as a 4K frame (for the squint view).
// Usage: node compose_plate.mjs <plate.png 1440x560> <overlay.png 3840x2160> <out.png>
import fs from 'node:fs';
import zlib from 'node:zlib';
const [plate, over, out] = process.argv.slice(2);
function read(file) {
  const b = fs.readFileSync(file); let p = 8, w, h, ct; const idat = [];
  while (p < b.length) { const len = b.readUInt32BE(p), t = b.toString('ascii', p + 4, p + 8), d = b.subarray(p + 8, p + 8 + len);
    if (t === 'IHDR') { w = d.readUInt32BE(0); h = d.readUInt32BE(4); ct = d[9]; if (d[8] !== 8) throw new Error('8-bit PNG expected'); }
    if (t === 'IDAT') idat.push(d); p += 12 + len; }
  const bpp = { 6: 4, 2: 3 }[ct], raw = zlib.inflateSync(Buffer.concat(idat)), st = w * bpp, px = Buffer.alloc(st * h);
  for (let y = 0; y < h; y++) { const f = raw[y * (st + 1)], src = y * (st + 1) + 1, o = y * st;
    for (let x = 0; x < st; x++) { const a = x >= bpp ? px[o + x - bpp] : 0, up = y ? px[o - st + x] : 0, c = x >= bpp && y ? px[o - st + x - bpp] : 0; let v = raw[src + x];
      if (f === 1) v += a; else if (f === 2) v += up; else if (f === 3) v += (a + up) >> 1;
      else if (f === 4) { const q = a + up - c, pa = Math.abs(q - a), pb = Math.abs(q - up), pc = Math.abs(q - c); v += pa <= pb && pa <= pc ? a : pb <= pc ? up : c; }
      px[o + x] = v & 255; } }
  return { w, h, bpp, px };
}
const lin = Float32Array.from({ length: 256 }, (_, i) => { const v = i / 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; });
const enc = (v) => Math.round(255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055));
const W = 3840, H = 2160, frame = new Float32Array(W * H * 3);
const pl = read(plate), ov = read(over);
if (pl.w !== 1440 || pl.h !== 560 || ov.w !== W) throw new Error('unexpected sizes');
for (let y = 0; y < 560; y++) for (let x = 0; x < 1440; x++) {
  const i = (y * 1440 + x) * pl.bpp, a = pl.bpp === 4 ? pl.px[i + 3] / 255 : 1, o = ((y + 1515) * W + x + 1200) * 3;
  for (let c = 0; c < 3; c++) frame[o + c] = lin[pl.px[i + c]] * a;
}
// The board's overlay is premultiplied in sRGB, as gen3.mjs lays it down.
const buf = Buffer.alloc((W * 3 + 1) * H);
for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
  const i = (y * W + x) * 4, o = (y * W + x) * 3, a = ov.px[i + 3];
  for (let c = 0; c < 3; c++) buf[y * (W * 3 + 1) + 1 + x * 3 + c] = Math.min(255, Math.round((a ? ov.px[i + c] : 0) + enc(Math.min(1, frame[o + c])) * (1 - a / 255)));
}
const T = Array.from({ length: 256 }, (_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; });
const crc = (b) => { let c = 0xffffffff; for (const x of b) c = T[(c ^ x) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
const chunk = (t, d) => { const l = Buffer.alloc(4), e = Buffer.alloc(4), body = Buffer.concat([Buffer.from(t), d]); l.writeUInt32BE(d.length); e.writeUInt32BE(crc(body)); return Buffer.concat([l, body, e]); };
const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(W, 0); ihdr.writeUInt32BE(H, 4); ihdr[8] = 8; ihdr[9] = 2;
fs.writeFileSync(out, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ihdr), chunk('IDAT', zlib.deflateSync(buf, { level: 6 })), chunk('IEND', Buffer.alloc(0))]));
