// The whole view in one lit scene: a look test (every moving part in place), not a deliverable.
import * as L from './lib.mjs'; import * as G from './geo2.mjs';
export function scene(opt) {
  const v = G.V[opt.view || 'cockpit']; G.plyFor(v); const at = [0, v.piv], main = opt.main ?? -16.5, split = opt.split ?? -4.4, parts = [G.rail(v, at), ...G.track(v, at, opt.track), ...G.doubleBaton(v, at), G.limiterStop(v, at), G.lensSetting(v, at)];
  if (opt.crystal !== false) parts.push(G.crystal(v, at));
  for (const a of opt.batons || [-54.2, -46.2, -38.2, -30.2, -22.1, -14.1, -6.1]) parts.push(L.mesh(`baton${a}`, at, 1, L.turned(G.baton(v), a), G.batonMats()));
  const put = (list, p, rot = 0) => list.map(q => { const r = L.rad(rot), c = Math.cos(r), s = Math.sin(r), [x, y] = q.at; return { ...q, at: [p[0] + x * c - y * s, p[1] + x * s + y * c], rot: (q.rot || 0) + rot }; });
  if (v.mech && opt.mech !== false) {
    parts.push(...G.perlage(), G.mainPlate(opt.plate || 'carbon'), ...put(G.goldWheel(40), at, main % 1.2));
    const w = opt.wheel ?? split; parts.push(...put(G.splitWheel(46), at, w % 22.5));
    for (let k = -3; k <= 3; k++) { const a = (w % 45) + k * 22.5, p = L.polar(G.MECH.boss[0], a); if (Math.abs(a) > 34) continue; parts.push(...put(k % 2 ? G.screw('pin', [0, 0], 2.6, 5.6, 35, G.m.steelHi(), 2) : G.ruby(), [p[0], p[1] + v.piv], a)); }
    parts.push(...put(G.columnWheel(), [G.MECH.col[0], G.MECH.col[1]], 8), ...G.leverParts(opt.closed ? { l: 0, r: 0 } : { l: 6, r: 3.6 }), ...G.bar());
  }
  if (opt.hands !== false) parts.push(...G.mainHand(v, at, main), ...G.splitHand(v, at, split));
  return parts;
}
if (process.argv[1].endsWith('all.mjs')) {
  const OUT = process.argv[2], scale = +(process.argv[3] || 1), samples = +(process.argv[4] || 64), opt = JSON.parse(process.argv[5] || '{}'), v = G.V[opt.view || 'cockpit'];
  L.render({ name: 'all', frame: opt.frame || v.env, scale, samples, parts: scene(opt), span: v.env[2], target: [0, -40], rig: opt.rig || {}, rigs: opt.rigs }, OUT);
}
