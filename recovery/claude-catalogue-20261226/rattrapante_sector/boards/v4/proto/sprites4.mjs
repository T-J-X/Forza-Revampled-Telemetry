// Every picture of the recipe (tools/asset-forge/src/recipes/rattrapante_sector.rs, `pictures`), rendered from the prototype's
// geometry while the build lane is busy: node sprites.mjs <outDir> [samples] [cockpit|hood|all] [name,name]
// Masters land in <outDir>/<file>/beauty_<key>.png at 2x; develop.mjs grades them into the runtime files.
import * as L from './lib.mjs'; import * as G from './geo4.mjs'; import fs from 'node:fs'; import path from 'node:path';
const STILL = [-135, -160, -110], TURN = [-60, -90, -120, -150, -180], C = G.MECH;
const put = (list, p, rot = 0) => list.map(q => { const r = L.rad(rot), c = Math.cos(r), s = Math.sin(r), [x, y] = q.at; return { ...q, at: [p[0] + x * c - y * s, p[1] + x * s + y * c], rot: (q.rot || 0) + rot }; });
const caster = () => L.lathe('column_caster', [C.col[0], C.col[1]], 0, [[27.5, 0, 0, true], [27.5, 5, 0, true], [25.4, 5, 0, true], [25.4, 15, 0, true], [0, 15, 0, false]], [G.m.wall()]);
/** The pictures of a view: { file, frame, origin, keys, parts() }; parts are built when they are rendered (they read the view's ply maps). */
/** Exposure of a picture's master: two stops of headroom for bright metal, whose polished edges clip at -3 (rose gold then turns yellow). */
export const stops = p => p.emission || /^(split|crystal)_/.test(p.file) ? -3 : -5;
export function pictures(v) {
  const piv = [0, v.piv], [b0, b1, bw] = v.baton, span = (r0, r1, h) => [-h, -r1, 2 * h, r1 - r0], hand = h => span(v.root - 4, v.tip + 6, h), lens = v.mech ? [-182, -752, 364, 280] : [-176, -724, 352, 236], t = v.tag;
  const out = [
    { file: `plate_${t}`, frame: v.env, origin: [0, 0], keys: STILL, parts: () => [G.rail(v, piv), ...G.track(v, piv), G.limiterStop(v, piv), G.counter(v),
      ...(v.mech ? [...G.floor(), G.mainPlate('ply'), G.lensSetting(v, piv), ...put(G.splitWheel(40, false), piv), caster(), ...G.bar()] : [])] },
    { file: `baton_${t}`, frame: span(b0 - 4, b1 + 4, bw / 2 + 4), origin: piv, keys: TURN, parts: () => [L.mesh('baton', [0, 0], 1, G.baton(v), G.batonMats())] },
    { file: `double_${t}`, frame: span(b0 - 4, b1 + 6, Math.ceil(v.dbl[0] + v.dbl[1] / 2 + 4)), origin: piv, keys: STILL, parts: () => G.doubleBaton(v, [0, 0]) },
    { file: `hand_${t}`, frame: hand(16), origin: piv, keys: TURN, parts: () => G.mainHand(v, [0, 0], 0) },
    { file: `split_${t}`, frame: hand(6), origin: piv, keys: TURN, parts: () => G.splitHand(v, [0, 0], 0) },
    { file: `setting_${t}`, frame: lens, origin: piv, keys: STILL, parts: () => [G.lensSetting(v, [0, 0])] },
    { file: `crystal_${t}`, frame: lens, origin: piv, keys: STILL, parts: () => [G.crystal(v, [0, 0])] },
  ];
  // the light the lamps throw on the metal round them (lights off); a colour channel a lamp
  out.push({ file: `lamps_${t}`, frame: [-260, -v.rail[0] - 10, 690, v.rail[0] + 10 + lens[1] + lens[3]], origin: piv, keys: [-135], emission: true, parts: () => G.lamps(v, [0, 0]) },
    { file: `inlay_${t}`, frame: [-20, -b1 - 18, 40, 40], origin: piv, keys: [-135], emission: true, parts: () => G.inlayLamp(v, [0, 0]) },
    { file: `lume_${t}`, frame: hand(16), origin: piv, keys: [-135], emission: true, parts: () => G.mainHand(v, [0, 0], 0).map(p => p.name === 'hand_lume' ? { ...p, mats: [{ kind: 'emission', name: 'lamp_lume', color: [1, 1, 1], emit_strength: 7 }] } : p) });
  if (v.mech) out.push(
    { file: 'wheel_teeth', frame: [-262, -484, 524, 84], origin: piv, keys: STILL, parts: () => G.splitWheel(33) },
    { file: 'wheel_pins', frame: [-42, -460, 84, 32], origin: piv, keys: TURN, parts: () => G.wheelPins() },
    { file: 'blade_l', frame: [-12, -14, 92, 42], origin: G.blade('l').foot, keys: STILL, parts: () => G.bladeParts('l').map(q => ({ ...q, at: [0, 0] })) },
    { file: 'blade_r', frame: [-80, -14, 92, 42], origin: G.blade('r').foot, keys: STILL, parts: () => G.bladeParts('r').map(q => ({ ...q, at: [0, 0] })) },
    { file: 'lever_l', frame: [-292, 122, 176, 84], origin: [0, 0], keys: STILL, parts: () => leverOf('l') },
    { file: 'lever_r', frame: [116, 122, 216, 118], origin: [0, 0], keys: STILL, parts: () => leverOf('r') },
    { file: 'column_wheel', frame: [-38, -38, 76, 76], origin: C.col.slice(0, 2), keys: TURN, parts: () => G.columnWheel().filter(p => !p.name.startsWith('column_screw')) },
    { file: 'column_screw', frame: [-14, -14, 28, 28], origin: C.col.slice(0, 2), keys: STILL, parts: () => G.columnWheel().filter(p => p.name.startsWith('column_screw')) },
    { file: 'bridge', frame: [-396, 184, 792, 56], origin: [0, 0], keys: STILL, parts: () => G.bar() });
  return out;
}
const leverOf = s => { const l = G.lever(s); return [L.mesh(`lever_${s}`, l.piv, 0, l.mesh, [G.m.arm(), G.m.steelHi(), G.m.wall()]), ...G.screw(`lever_screw_${s}`, l.piv, 11.6, 9.0, s === 'l' ? 28 : -18, G.m.blued(), 3)]; };
/** True when every picture of a scene is on disk and whole, so a second hold of the lane goes on where the first one stopped. */
const whole = f => { try { const b = fs.readFileSync(f); return b.length > 60 && b.toString('latin1', b.length - 8, b.length - 4) === 'IEND'; } catch { return false; } };
const finished = (dir, p) => (p.emission ? ['emission.png'] : p.keys.map((_, i) => `beauty_${i}.png`)).every(n => whole(path.join(dir, p.file, n)));
if (/[\\/]sprites4\.mjs$/.test(process.argv[1] || '')) {
  const [, , OUT, samples = '96', which = 'all', names] = process.argv, only = names && names.split(',');
  for (const v of [G.V.cockpit, G.V.hood]) { if (which !== 'all' && which !== v.tag) continue; G.plyFor(v); const list = [];
    for (const p of pictures(v)) { if (only && !only.some(n => p.file.startsWith(n))) continue; if (finished(OUT, p)) { console.log('have', p.file); continue; }
      list.push({ dir: path.join(OUT, p.file), sc: { name: p.file, frame: p.frame, scale: 2, samples: +samples, parts: p.parts(), span: v.env[2], target: [-p.origin[0], -40 - p.origin[1]], rig: { rig: /^(baton|double)_/.test(p.file) ? 'marks' : 'film9', exposure: stops(p) }, keys: p.keys, emission: p.emission, beauty: !p.emission } }); } L.renderAll(list); }
}
