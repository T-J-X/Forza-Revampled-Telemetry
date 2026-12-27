// Tiny PNG helper (8-bit RGB/RGBA, no interlace): decode, encode, area-average scale in linear light, composite.
import fs from 'node:fs'; import zlib from 'node:zlib';
export function decode(p) {
  const b = fs.readFileSync(p); let o = 8, w, h, ct, idat = [];
  while (o < b.length) { const n = b.readUInt32BE(o), ty = b.toString('latin1', o + 4, o + 8), d = b.subarray(o + 8, o + 8 + n); if (ty === 'IHDR') { w = d.readUInt32BE(0); h = d.readUInt32BE(4); if (d[8] !== 8 || d[12]) throw new Error('unsupported png'); ct = d[9]; } else if (ty === 'IDAT') idat.push(d); o += 12 + n; }
  const ch = ct === 6 ? 4 : ct === 2 ? 3 : (() => { throw new Error('colour type ' + ct); })(), raw = zlib.inflateSync(Buffer.concat(idat)), st = w * ch, out = new Uint8Array(w * h * 4); let prev = new Uint8Array(st);
  for (let y = 0, i = 0; y < h; y++) { const ft = raw[i++], cur = new Uint8Array(st); for (let x = 0; x < st; x++, i++) { const a = x >= ch ? cur[x - ch] : 0, up = prev[x], c = x >= ch ? prev[x - ch] : 0; let v = raw[i]; if (ft === 1) v += a; else if (ft === 2) v += up; else if (ft === 3) v += (a + up) >> 1; else if (ft === 4) { const q = a + up - c, pa = Math.abs(q - a), pb = Math.abs(q - up), pc = Math.abs(q - c); v += pa <= pb && pa <= pc ? a : pb <= pc ? up : c; } cur[x] = v & 255; } for (let x = 0; x < w; x++) { const s = x * ch, t = (y * w + x) * 4; out[t] = cur[s]; out[t + 1] = cur[s + 1]; out[t + 2] = cur[s + 2]; out[t + 3] = ch === 4 ? cur[s + 3] : 255; } prev = cur; }
  return { w, h, d: out };
}
const crcT = new Uint32Array(256).map((_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; });
const crc = b => { let c = 0xffffffff; for (const v of b) c = crcT[(c ^ v) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
export function encode(p, im) {
  const raw = Buffer.alloc((im.w * 3 + 1) * im.h); for (let y = 0, o = 0; y < im.h; y++) { raw[o++] = 0; for (let x = 0; x < im.w; x++) { const s = (y * im.w + x) * 4; raw[o++] = im.d[s]; raw[o++] = im.d[s + 1]; raw[o++] = im.d[s + 2]; } }
  const chunk = (ty, d) => { const h = Buffer.alloc(8); h.writeUInt32BE(d.length); h.write(ty, 4, 'latin1'); const c = Buffer.alloc(4); c.writeUInt32BE(crc(Buffer.concat([h.subarray(4), d]))); return Buffer.concat([h, d, c]); };
  const ih = Buffer.alloc(13); ih.writeUInt32BE(im.w, 0); ih.writeUInt32BE(im.h, 4); ih[8] = 8; ih[9] = 2;
  fs.writeFileSync(p, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ih), chunk('IDAT', zlib.deflateSync(raw, { level: 6 })), chunk('IEND', Buffer.alloc(0))]));
}
const lin = new Float32Array(256).map((_, i) => { const c = i / 255; return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; });
const enc = v => Math.round(255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055));
export function region(im, x0, y0, w, h) { const d = new Uint8Array(w * h * 4); for (let y = 0; y < h; y++) d.set(im.d.subarray(((y0 + y) * im.w + x0) * 4, ((y0 + y) * im.w + x0 + w) * 4), y * w * 4); return { w, h, d }; }
export function scale(im, s) {
  const w = Math.round(im.w * s), h = Math.round(im.h * s), d = new Uint8Array(w * h * 4), k = 1 / s;
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { let r = 0, g = 0, b = 0, a = 0, n = 0; const X0 = x * k, X1 = X0 + k, Y0 = y * k, Y1 = Y0 + k; for (let v = Math.floor(Y0); v < Math.min(im.h, Math.ceil(Y1)); v++) { const wy = Math.min(v + 1, Y1) - Math.max(v, Y0); for (let u = Math.floor(X0); u < Math.min(im.w, Math.ceil(X1)); u++) { const q = wy * (Math.min(u + 1, X1) - Math.max(u, X0)), i = (v * im.w + u) * 4; r += q * lin[im.d[i]]; g += q * lin[im.d[i + 1]]; b += q * lin[im.d[i + 2]]; a += q * im.d[i + 3]; n += q; } } const t = (y * w + x) * 4; d[t] = enc(r / n); d[t + 1] = enc(g / n); d[t + 2] = enc(b / n); d[t + 3] = a / n; }
  return { w, h, d };
}
// lays `top` on `bot` at (x,y), inside a rounded rectangle of radius r
export function lay(bot, top, x0, y0, r = 0) { for (let y = 0; y < top.h; y++) for (let x = 0; x < top.w; x++) { const cx = Math.max(r, Math.min(top.w - r, x + 0.5)), cy = Math.max(r, Math.min(top.h - r, y + 0.5)), m = r ? Math.max(0, Math.min(1, r - Math.hypot(x + 0.5 - cx, y + 0.5 - cy) + 0.5)) : 1; if (m <= 0) continue; const s = (y * top.w + x) * 4, t = ((y0 + y) * bot.w + x0 + x) * 4; for (let c = 0; c < 3; c++) bot.d[t + c] = enc(lin[bot.d[t + c]] * (1 - m) + lin[top.d[s + c]] * m); } return bot; }
