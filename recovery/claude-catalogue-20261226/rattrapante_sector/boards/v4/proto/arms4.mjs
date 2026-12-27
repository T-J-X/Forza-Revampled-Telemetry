// The left arm on the processor, 6x, beside its earlier shape. node arms4.mjs <out.png>
import * as G from './geo4.mjs'; import { writePNG } from './png.mjs'; import { tris, raster, shade } from './prev4.mjs'; import * as L4 from './lib.mjs';
const v = G.V.cockpit, SS = 4, Z = 6, L = G.lever('l'), bx = [-286, 126, 164, 74], enc = c => c <= .0031308 ? c * 12.92 : 1.055 * Math.min(1, c) ** (1 / 2.4) - .055, W = bx[2] * Z, H = bx[3] * Z, px = new Float32Array(W * H * 4).fill(1);
const part = [L4.mesh('arm', L.piv, 0, L.mesh, [G.m.arm(), G.m.steelHi(), G.m.wall()])];
const im = shade(raster(tris(part), bx, SS), { rig: 'film9', az: -135, v, span: v.env[2], target: [0, 0], spp: 96 });
for (let y = 0; y < bx[3]; y++) for (let x = 0; x < bx[2]; x++) { const s = [0, 0, 0]; for (let j = 0; j < SS; j++) for (let i = 0; i < SS; i++) for (let c = 0; c < 3; c++) s[c] += im.px[((y * SS + j) * im.W + x * SS + i) * 4 + c] / SS / SS; for (let b = 0; b < Z; b++) for (let a = 0; a < Z; a++) for (let c = 0; c < 3; c++) px[((y * Z + b) * W + x * Z + a) * 4 + c] = enc(2.2 * s[c]); }
writePNG(process.argv[2], { W, H, px }, true);
