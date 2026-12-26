// usage: node view.mjs <in.f32> <out.png> [layout x y scale] : linear floats of the CPU preview to a PNG through the recipe's two roll-offs, with luminance figures
import { readFileSync } from 'node:fs';
import { savePng } from 'file:///D:/FH6/dashes/aero_smoke_tunnel/boards/gen/r3/png.mjs';
import * as C from 'file:///D:/FH6/dashes/aero_smoke_tunnel/boards/gen/r3/car.mjs';
const [i, o, layout = 'full', x0 = '-720', y0 = '-320', sc = '1'] = process.argv.slice(2), b = readFileSync(i), w = b.readUInt32LE(0), h = b.readUInt32LE(4), f = new Float32Array(b.buffer.slice(b.byteOffset + 8, b.byteOffset + 8 + w * h * 16));
const [cx, cy, K] = layout === 'compact' ? [-190, 52, 1.3] : [0, 0, 0.95], onCar = (x, y) => { x = (x - cx) / K; y = (y - cy) / K; return (Math.abs(y) < 120 && Math.abs(x) < C.halfW(y)) || C.wingField(x, y) > 0 || C.mirrorField(x, y) > 0; };
const bend = (y, k, c) => (y > k ? k + (c - k) * (1 - Math.exp(-(y - k) / (c - k))) : y), lin = new Float32Array(w * h * 3), H = [], A = [];
for (let q = 0; q < w * h; q++) { const X = +x0 + (q % w + 0.5) / sc, Y = +y0 + (Math.floor(q / w) + 0.5) / sc, car = onCar(X, Y), y = 0.2126 * f[q * 4] + 0.7152 * f[q * 4 + 1] + 0.0722 * f[q * 4 + 2], z = car ? bend(y, 0.30, 0.75) : bend(y, 0.12, 0.35), g = y > 1e-9 ? z / y : 0; for (let c = 0; c < 3; c++) lin[q * 3 + c] = f[q * 4 + c] * g; if (z > 0.004) (car ? A : H).push(z); }
savePng(o, w, h, lin); const q = (a, p) => { a.sort((m, n) => m - n); return a.length ? a[Math.min(a.length - 1, Math.floor(a.length * p))].toFixed(3) : '-'; };
console.log(o.split('/').pop(), w, h, '| hardware: median', q(H, .5), 'p95', q(H, .95), 'max', q(H, 1), '| car: p10', q(A, .1), 'median', q(A, .5), 'p95', q(A, .95), 'max', q(A, 1));
