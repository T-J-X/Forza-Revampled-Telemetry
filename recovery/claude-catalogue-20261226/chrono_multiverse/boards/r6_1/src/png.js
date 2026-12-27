// Minimal PNG reader and writer (zlib only) and sRGB helpers. Scratch tool.
'use strict';
const zlib = require('zlib'), fs = require('fs');
const dec = (c) => (c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4));
const enc = (v) => { v = Math.min(1, Math.max(0, v)); return v <= 0.0031308 ? v * 12.92 : 1.055 * Math.pow(v, 1 / 2.4) - 0.055; };
const LUT = Float64Array.from({ length: 256 }, (_, i) => dec(i / 255));
const CRC = Int32Array.from({ length: 256 }, (_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c; });
function crc(b) { let c = -1; for (let i = 0; i < b.length; i++) c = CRC[(c ^ b[i]) & 255] ^ (c >>> 8); return (c ^ -1) >>> 0; }
function chunk(t, d) { const l = Buffer.alloc(4); l.writeUInt32BE(d.length); const td = Buffer.concat([Buffer.from(t), d]); const c = Buffer.alloc(4); c.writeUInt32BE(crc(td)); return Buffer.concat([l, td, c]); }
function write(w, h, ch, px) {
  const st = w * ch, raw = Buffer.alloc((st + 1) * h);
  for (let y = 0; y < h; y++) { raw[y * (st + 1)] = 0; px.copy(raw, y * (st + 1) + 1, y * st, (y + 1) * st); }
  const ih = Buffer.alloc(13); ih.writeUInt32BE(w, 0); ih.writeUInt32BE(h, 4); ih[8] = 8; ih[9] = ch === 4 ? 6 : 2;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ih), chunk('IDAT', zlib.deflateSync(raw, { level: 6 })), chunk('IEND', Buffer.alloc(0))]);
}
// premultiplied linear float RGBA over black -> 8-bit sRGB
function encodeLinear(w, h, f, bg = 0) {
  const b = Buffer.alloc(w * h * 3);
  for (let i = 0; i < w * h; i++) for (let c = 0; c < 3; c++) b[i * 3 + c] = Math.round(enc(f[i * 4 + c] + bg * (1 - f[i * 4 + 3])) * 255);
  return write(w, h, 3, b);
}
// 8 or 16 bit, grey / RGB / RGBA PNG -> straight 8-bit-ish floats 0..1 {w,h,px RGBA}
function read(file) {
  const buf = fs.readFileSync(file);
  let p = 8, w, h, ct, bd; const id = []; let pal = null, trns = null;
  while (p < buf.length) {
    const len = buf.readUInt32BE(p), t = buf.toString('ascii', p + 4, p + 8), d = buf.subarray(p + 8, p + 8 + len);
    if (t === 'IHDR') { w = d.readUInt32BE(0); h = d.readUInt32BE(4); bd = d[8]; ct = d[9]; if (d[12]) throw new Error('interlaced'); } else if (t === 'IDAT') id.push(d); else if (t === 'PLTE') pal = d; else if (t === 'tRNS') trns = d;
    p += 12 + len;
  }
  const ch = { 2: 3, 6: 4, 0: 1, 4: 2, 3: 1 }[ct]; if (!ch) throw new Error('colour type ' + ct);
  const by = bd / 8, bpp = ch * by, st = w * bpp, raw = zlib.inflateSync(Buffer.concat(id));
  const out = new Float32Array(w * h * 4); let prev = Buffer.alloc(st), q = 0;
  for (let y = 0; y < h; y++) {
    const ft = raw[q++], line = Buffer.from(raw.subarray(q, q + st)); q += st;
    for (let i = 0; i < st; i++) {
      const a = i >= bpp ? line[i - bpp] : 0, b = prev[i], c = i >= bpp ? prev[i - bpp] : 0; let v = 0;
      if (ft === 1) v = a; else if (ft === 2) v = b; else if (ft === 3) v = (a + b) >> 1;
      else if (ft === 4) { const pp = a + b - c, pa = Math.abs(pp - a), pb = Math.abs(pp - b), pc = Math.abs(pp - c); v = pa <= pb && pa <= pc ? a : pb <= pc ? b : c; }
      line[i] = (line[i] + v) & 255;
    }
    const g = (x, c) => (by === 2 ? line.readUInt16BE((x * ch + c) * 2) / 65535 : line[x * ch + c] / 255);
    for (let x = 0; x < w; x++) {
      const o = (y * w + x) * 4;
      if (pal) { const k = line[x]; out[o] = pal[k * 3] / 255; out[o + 1] = pal[k * 3 + 1] / 255; out[o + 2] = pal[k * 3 + 2] / 255; out[o + 3] = trns && k < trns.length ? trns[k] / 255 : 1; }
      else if (ch >= 3) { out[o] = g(x, 0); out[o + 1] = g(x, 1); out[o + 2] = g(x, 2); out[o + 3] = ch === 4 ? g(x, 3) : 1; }
      else { out[o] = out[o + 1] = out[o + 2] = g(x, 0); out[o + 3] = ch === 2 ? g(x, 1) : 1; }
    }
    prev = line;
  }
  return { w, h, px: out };
}
module.exports = { dec, enc, LUT, write, encodeLinear, read };
