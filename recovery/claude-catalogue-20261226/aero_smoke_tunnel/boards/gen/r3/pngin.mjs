// PNG reader (8/16 bit, grey, RGB, RGBA, not interlaced) -> { w, h, lin: Float32Array rgb linear, a: Float32Array }
import { readFileSync } from 'node:fs';
import { inflateSync } from 'node:zlib';
export function readPng(path) {
  const b = readFileSync(path); let p = 8, w, h, bd, ct; const id = [];
  while (p < b.length) { const n = b.readUInt32BE(p), t = b.toString('latin1', p + 4, p + 8), d = b.subarray(p + 8, p + 8 + n); if (t === 'IHDR') { w = d.readUInt32BE(0); h = d.readUInt32BE(4); bd = d[8]; ct = d[9]; } else if (t === 'IDAT') id.push(d); else if (t === 'IEND') break; p += 12 + n; }
  const ch = { 0: 1, 2: 3, 4: 2, 6: 4 }[ct], bp = ch * bd / 8, st = w * bp, r = inflateSync(Buffer.concat(id)); let prev = new Uint8Array(st);
  const lut = new Float32Array(65536); for (let i = 0; i < 65536; i++) { const v = i / 65535; lut[i] = v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }
  const lin = new Float32Array(w * h * 3), a = new Float32Array(w * h).fill(1);
  for (let y = 0; y < h; y++) {
    const f = r[y * (st + 1)], s = r.subarray(y * (st + 1) + 1, (y + 1) * (st + 1)), o = new Uint8Array(st);
    for (let i = 0; i < st; i++) { const l = i >= bp ? o[i - bp] : 0, u = prev[i], c = i >= bp ? prev[i - bp] : 0; let v = s[i]; if (f === 1) v += l; else if (f === 2) v += u; else if (f === 3) v += (l + u) >> 1; else if (f === 4) { const q = l + u - c, A = Math.abs(q - l), B = Math.abs(q - u), C = Math.abs(q - c); v += A <= B && A <= C ? l : B <= C ? u : c; } o[i] = v; }
    for (let x = 0; x < w; x++) { const i = x * bp, g = (k) => bd === 16 ? (o[i + 2 * k] << 8) | o[i + 2 * k + 1] : o[i + k] * 257; const q = (y * w + x) * 3; if (ch >= 3) { lin[q] = lut[g(0)]; lin[q + 1] = lut[g(1)]; lin[q + 2] = lut[g(2)]; } else lin[q] = lin[q + 1] = lin[q + 2] = lut[g(0)]; if (ch === 4 || ch === 2) a[y * w + x] = g(ch - 1) / 65535; }
    prev = o;
  }
  return { w, h, lin, a };
}
// premultiplied box reduction in linear light
export function half(im, n = 2) { const w = im.w / n | 0, h = im.h / n | 0, lin = new Float32Array(w * h * 3), a = new Float32Array(w * h), k = 1 / (n * n); for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { let r = 0, g = 0, b = 0, A = 0; for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) { const q = (y * n + j) * im.w + x * n + i, al = im.a[q]; r += im.lin[q * 3] * al; g += im.lin[q * 3 + 1] * al; b += im.lin[q * 3 + 2] * al; A += al; } const q = y * w + x; lin[q * 3] = r * k; lin[q * 3 + 1] = g * k; lin[q * 3 + 2] = b * k; a[q] = A * k; } return { w, h, lin, a, premul: true }; }
export const lum = (r, g, b) => 0.2126 * r + 0.7152 * g + 0.0722 * b;
export const knee = (y, k, c) => y <= k ? y : k + (c - k) * (1 - Math.exp(-(y - k) / (c - k)));
