// The housing's chamfer: roughness, slope and gain against ruling G29. node rim6.mjs
import * as G from './geo4.mjs'; import { tris, raster, shade } from './prev4.mjs';
const v = G.V.cockpit, F = [-740, -260, 1480, 522], [knee, max] = [.10, .34];
for (const slope of [.35, .55]) for (const rough of [.45, .60, .75]) { process.env.RIM_R = String(rough); const R = raster(tris([G.caseRim(slope)]), F, 1);
  for (const az of [-135, -110]) { const im = shade(R, { rig: 'film9', az, v, span: v.env[2], target: [0, -40 - v.piv], spp: 32, exposure: -5 }), P = []; for (let i = 0; i < im.W * im.H; i++) { const x = F[0] + i % im.W + .5, y = F[1] + Math.floor(i / im.W) + .5, d = G.caseField(x, y); if (d > .7 && d < 2.3) P.push(.2126 * im.px[i * 4] + .7152 * im.px[i * 4 + 1] + .0722 * im.px[i * 4 + 2]); }
    P.sort((a, b) => a - b); const raw = t => P[Math.floor(t * (P.length - 1))]; const g = .20 / 1; const roll = y => y > knee ? knee + (y - knee) / (1 + (y - knee) / (max - knee)) : y; let gain = 1.2; for (let k = 0; k < 40; k++) { const p = roll(raw(.95) * gain); gain *= p > .195 ? .97 : 1.03; }
    const q = t => roll(raw(t) * gain).toFixed(3); console.log(`slope ${slope} rough ${rough} key ${az}: gain for p95 .195 = ${gain.toFixed(2)} | p5 ${q(.05)} p25 ${q(.25)} median ${q(.5)} p75 ${q(.75)} p95 ${q(.95)} max ${q(1)}`); } }
