// The bridge's jewel on the processor, 8x. node ruby4.mjs <out.png>
import * as G from './geo4.mjs'; import { writePNG } from './png.mjs'; import { tris, raster, shade } from './prev4.mjs';
const v = G.V.cockpit, SS = 5, Z = 8, bx = [-36, 192, 72, 52], enc = c => c <= .0031308 ? c * 12.92 : 1.055 * Math.min(1, c) ** (1 / 2.4) - .055, W = bx[2] * 3 * Z, H = bx[3] * Z, px = new Float32Array(W * H * 4).fill(1);
[-110, -135, -160].forEach((k, n) => { const im = shade(raster(tris(G.bar()), bx, SS), { rig: 'film9', az: k, v, span: v.env[2], target: [0, 0], spp: 128 });
  for (let y = 0; y < bx[3]; y++) for (let x = 0; x < bx[2]; x++) { const s = [0, 0, 0]; for (let j = 0; j < SS; j++) for (let i = 0; i < SS; i++) for (let c = 0; c < 3; c++) s[c] += im.px[((y * SS + j) * im.W + x * SS + i) * 4 + c] / SS / SS; for (let b = 0; b < Z; b++) for (let a = 0; a < Z; a++) for (let c = 0; c < 3; c++) px[((y * Z + b) * W + (n * bx[2] + x) * Z + a) * 4 + c] = enc(2.2 * s[c]); } });
writePNG(process.argv[2], { W, H, px }, true);
