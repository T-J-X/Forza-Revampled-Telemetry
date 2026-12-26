// Tiny PNG writer (8-bit RGB) for the scratch generators.
import { writeFileSync } from 'node:fs';
import { deflateSync } from 'node:zlib';
const crcT = new Int32Array(256).map((_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c; });
const crc = (b) => { let c = -1; for (const x of b) c = crcT[(c ^ x) & 255] ^ (c >>> 8); return (c ^ -1) >>> 0; };
const chunk = (t, d) => { const l = Buffer.alloc(4); l.writeUInt32BE(d.length); const td = Buffer.concat([Buffer.from(t), d]); const c = Buffer.alloc(4); c.writeUInt32BE(crc(td)); return Buffer.concat([l, td, c]); };
export const enc = (x) => { x = Math.max(0, Math.min(1, x)); return x <= 0.0031308 ? 12.92 * x : 1.055 * Math.pow(x, 1 / 2.4) - 0.055; };
// lin: Float32Array rgb linear, optional alpha Float32Array (straight)
export function savePng(path, W, H, lin, alpha = null, dither = false) {
  const ch = alpha ? 4 : 3, raw = Buffer.alloc((W * ch + 1) * H);
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const o = y * (W * ch + 1) + 1 + x * ch, i = (y * W + x) * 3;
    const n = dither ? (((Math.imul(x * 1973 + y * 9277 + 26699, 1103515245) >>> 16) & 255) / 255 - 0.5) : 0;
    for (let c = 0; c < 3; c++) raw[o + c] = Math.max(0, Math.min(255, Math.round(255 * enc(lin[i + c]) + (lin[i + c] > 0 ? n : 0))));
    if (alpha) raw[o + 3] = Math.max(0, Math.min(255, Math.round(255 * alpha[y * W + x])));
  }
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(W, 0); ihdr.writeUInt32BE(H, 4); ihdr[8] = 8; ihdr[9] = alpha ? 6 : 2;
  writeFileSync(path, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ihdr), chunk('IDAT', deflateSync(raw, { level: 6 })), chunk('IEND', Buffer.alloc(0))]));
}
