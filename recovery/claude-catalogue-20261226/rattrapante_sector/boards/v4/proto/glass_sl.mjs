// The hood's sapphire: which bevel catches the strip lamps at rest and in both swings. SL=slope node glass_sl.mjs view
import * as G from './geo4_sl.mjs'; import { tris, raster, shade } from './prev4.mjs';
const v = G.V[process.argv[2]], F = v.lensFrame || process.argv[3].split(',').map(Number), Q = 1;
const part = G.crystal(v, [0, 0]); const R = raster(tris([part].flat()), F, Q); const out = [];
for (const az of [-135, -160, -110]) { const im = shade(R, { rig: 'film9', az, v, span: v.env[2], target: [0, -40 - v.piv], spp: 16, exposure: -5 }); let mx = 0, n = 0, at = 0; for (let i = 0; i < im.W * im.H; i++) { const Y = .2126 * im.px[i * 4] + .7152 * im.px[i * 4 + 1] + .0722 * im.px[i * 4 + 2]; if (Y > mx) { mx = Y; at = i; } if (Y > .02) n++; } out.push(`${az}: max ${mx.toFixed(3)} at ${at % im.W},${Math.floor(at / im.W)} lit ${n}`); }
console.log(process.argv[2], process.env.SL || .5, out.join(' | '));
