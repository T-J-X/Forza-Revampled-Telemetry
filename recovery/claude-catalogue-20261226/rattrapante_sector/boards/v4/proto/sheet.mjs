// node sheet.mjs <out.png> '<json opts>' '<json [ {label opts}, ... ]>' : one raster, many rigs, stacked (each opts entry overrides rig / lights / gain / az ...)
import * as L from './lib.mjs'; import * as G from './geo2.mjs'; import { writePNG } from './png.mjs'; import { scene } from './all.mjs'; import { tris, raster, shade, finish } from './prev.mjs';
const [, , out, a, b] = process.argv, o = JSON.parse(a), list = JSON.parse(b), v = G.V[o.view || 'cockpit'], box = o.crop || v.env, ss = o.ss || 1, t0 = Date.now(), R = raster(tris(scene(o)), box, ss), ims = [];
console.log('raster', Date.now() - t0, 'ms');
for (const r of list) { const q = { ...o, ...r }, f = finish(shade(R, { ...q, v, span: v.env[2] }), ss, q.knee ?? .12, q.cap ?? .35, q.gain2 ?? 1, q.zoom || 1); console.log(JSON.stringify(r).slice(0, 90), f.stat); ims.push(f); }
const cols = o.cols || 1, W = ims[0].W, H = ims[0].H, rows = Math.ceil(ims.length / cols), px = new Float32Array(W * cols * H * rows * 4).fill(1);
ims.forEach((f, i) => { const cx = (i % cols) * W, cy = Math.floor(i / cols) * H; for (let y = 0; y < H; y++) px.set(f.px.subarray(y * W * 4, (y + 1) * W * 4), ((cy + y) * W * cols + cx) * 4); });
writePNG(out, { W: W * cols, H: H * rows, px }, true); console.log(out.split('/').pop(), W * cols, H * rows, Date.now() - t0, 'ms');
