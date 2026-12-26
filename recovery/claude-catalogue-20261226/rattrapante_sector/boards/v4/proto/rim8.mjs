// The housing's chamfer in a studio of its own: a soft ring all round, one strip on the key's side. node rim7.mjs [out dir]
import * as G from './geo4.mjs'; import { writePNG } from './png.mjs'; import { tris, raster, shade } from './prev4.mjs'; import fs from 'node:fs';
const v = G.V.cockpit, OUT = process.argv[2], F = [-740, -260, 1480, 522], [knee, max] = [.10, .34], GAIN = 1.2, enc = c => c <= .0031308 ? c * 12.92 : 1.055 * Math.min(1, c) ** (1 / 2.4) - .055, Q = OUT ? 2 : 1; if (OUT) fs.mkdirSync(OUT, { recursive: true });
const W = [1, .985, .96], ring = (p, el = 32) => p.map((q, i) => [`fill${i}`, i * 45, el, 1.7, 1.42, .42, q, i > 2 && i < 6 ? [.95, .975, 1] : W, 1]);
const SETS = {
  d: [['ring_key', 5, 32, 1.7, .40, .30, .45, [1, .98, .94], 1], ...ring([.68, .64, .58, .46, .38, .46, .58, .64])],
  e: [['ring_key', 5, 32, 1.7, .30, .30, .70, [1, .98, .94], 1], ...ring([.55, .55, .55, .46, .36, .46, .55, .55])],
  f: [['ring_key', 5, 32, 1.7, .25, .30, .90, [1, .98, .94], 1], ...ring([.55, .60, .62, .50, .36, .50, .62, .60])],
};
for (const [name, rough] of [['d', .30], ['e', .30], ['f', .30], ['f', .20]]) { process.env.RIM_R = String(rough); const R = raster(tris([G.caseRim(.55)]), F, Q);
  for (const az of OUT ? [-135] : [-135, -160, -110]) { const im = shade(R, { lights: SETS[name], az, v, span: v.env[2], target: [0, -40 - v.piv], spp: OUT ? 64 : 24, exposure: -5 }), P = [], o = new Float32Array(im.W * im.H * 4); let bright = [0, 0, 0];
    for (let i = 0; i < im.W * im.H; i++) { const x = F[0] + (i % im.W + .5) / Q, y = F[1] + (Math.floor(i / im.W) + .5) / Q, d = G.caseField(x, y); let [r, g, b] = [0, 1, 2].map(c => im.px[i * 4 + c] * GAIN), Y = .2126 * r + .7152 * g + .0722 * b; if (Y > knee) { const y2 = knee + (Y - knee) / (1 + (Y - knee) / (max - knee)); r *= y2 / Y; g *= y2 / Y; b *= y2 / Y; Y = y2; } if (d > .7 && d < 2.3) { P.push(Y); if (Y > bright[0]) bright = [Y, x, y]; } [r, g, b].forEach((c, k) => { o[i * 4 + k] = enc(c); }); o[i * 4 + 3] = 1; }
    P.sort((a, b) => a - b); const q = t => P[Math.floor(t * (P.length - 1))].toFixed(3); console.log(name, 'rough', rough, 'key', az, 'p5', q(.05), 'p25', q(.25), 'median', q(.5), 'p75', q(.75), 'p95', q(.95), 'max', q(1), 'brightest at', bright.slice(1).map(Math.round).join(',')); if (OUT) writePNG(`${OUT}/${name}${rough * 100}.png`, { W: im.W, H: im.H, px: o }, false); } }
