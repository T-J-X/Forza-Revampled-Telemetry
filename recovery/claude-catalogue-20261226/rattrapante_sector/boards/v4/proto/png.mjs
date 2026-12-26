// Minimal PNG codec for the v3 board compositor (8/16-bit gray, RGB, RGBA; non-interlaced). Float RGBA in 0..1, straight alpha.
import fs from 'node:fs'; import zlib from 'node:zlib';
export function readPNG(path) {
  const b = fs.readFileSync(path); let p = 8, W, H, depth, ct, idat = [], pal = null, trn = null;
  while (p < b.length) { const len = b.readUInt32BE(p), type = b.toString('ascii', p + 4, p + 8), d = b.subarray(p + 8, p + 8 + len);
    if (type === 'PLTE') pal = d; else if (type === 'tRNS') trn = d; else if (type === 'IHDR') { W = d.readUInt32BE(0); H = d.readUInt32BE(4); depth = d[8]; ct = d[9]; if (d[12]) throw new Error('interlaced'); }
    else if (type === 'IDAT') idat.push(d); else if (type === 'IEND') break; p += 12 + len; }
  const ch = { 0: 1, 2: 3, 3: 1, 4: 2, 6: 4 }[ct]; if (!ch || (depth !== 8 && depth !== 16)) throw new Error(`png ct ${ct} depth ${depth}`);
  const bpp = ch * depth / 8, stride = W * bpp, raw = zlib.inflateSync(Buffer.concat(idat)), out = Buffer.alloc(H * stride);
  for (let y = 0; y < H; y++) { const ft = raw[y * (stride + 1)], src = y * (stride + 1) + 1, o = y * stride;
    for (let x = 0; x < stride; x++) { const a = x >= bpp ? out[o + x - bpp] : 0, up = y ? out[o - stride + x] : 0, c = y && x >= bpp ? out[o - stride + x - bpp] : 0, v = raw[src + x];
      let r; switch (ft) { case 0: r = v; break; case 1: r = v + a; break; case 2: r = v + up; break; case 3: r = v + ((a + up) >> 1); break;
        case 4: { const pp = a + up - c, pa = Math.abs(pp - a), pb = Math.abs(pp - up), pc = Math.abs(pp - c); r = v + (pa <= pb && pa <= pc ? a : pb <= pc ? up : c); break; } default: throw new Error('filter'); }
      out[o + x] = r & 255; } }
  if (ct === 3) { const q = new Float32Array(W * H * 4); for (let i = 0; i < W * H; i++) { const k = out[i]; q.set([pal[k * 3] / 255, pal[k * 3 + 1] / 255, pal[k * 3 + 2] / 255, trn && k < trn.length ? trn[k] / 255 : 1], i * 4); } return { W, H, px: q }; }
  const px = new Float32Array(W * H * 4), mx = depth === 16 ? 65535 : 255;
  for (let i = 0; i < W * H; i++) { const g = k => depth === 16 ? out.readUInt16BE((i * ch + k) * 2) / mx : out[i * ch + k] / mx;
    if (ch === 1) { const v = g(0); px.set([v, v, v, 1], i * 4); } else if (ch === 2) { const v = g(0); px.set([v, v, v, g(1)], i * 4); }
    else if (ch === 3) px.set([g(0), g(1), g(2), 1], i * 4); else px.set([g(0), g(1), g(2), g(3)], i * 4); }
  return { W, H, px };
}
const crcT = new Int32Array(256).map((_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xEDB88320 ^ (c >>> 1) : c >>> 1; return c; });
const crc = buf => { let c = -1; for (const v of buf) c = crcT[(c ^ v) & 255] ^ (c >>> 8); return (c ^ -1) >>> 0; };
const chunk = (t, d) => { const l = Buffer.alloc(4); l.writeUInt32BE(d.length); const td = Buffer.concat([Buffer.from(t, 'ascii'), d]); const c = Buffer.alloc(4); c.writeUInt32BE(crc(td)); return Buffer.concat([l, td, c]); };
export function writePNG(path, img, rgbOnly = true) {   // 8-bit RGB (alpha dropped) or RGBA
  const { W, H, px } = img, ch = rgbOnly ? 3 : 4, raw = Buffer.alloc(H * (W * ch + 1));
  for (let y = 0; y < H; y++) { raw[y * (W * ch + 1)] = 0; for (let x = 0; x < W; x++) for (let k = 0; k < ch; k++) raw[y * (W * ch + 1) + 1 + x * ch + k] = Math.round(Math.min(1, Math.max(0, px[(y * W + x) * 4 + k])) * 255); }
  const ih = Buffer.alloc(13); ih.writeUInt32BE(W, 0); ih.writeUInt32BE(H, 4); ih[8] = 8; ih[9] = rgbOnly ? 2 : 6;
  fs.writeFileSync(path, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ih), chunk('IDAT', zlib.deflateSync(raw, { level: 6 })), chunk('IEND', Buffer.alloc(0))]));
}
