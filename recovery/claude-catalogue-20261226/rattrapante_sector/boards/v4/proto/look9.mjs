// Second look test of the orchestrator's points 5 to 7: waved plies, deeper sinks, a stone with depth. node look9.mjs <out dir> <ply dir>
import path from 'node:path'; import * as L from './lib.mjs'; import * as G from './geo4.mjs'; import { scene } from './all4.mjs';
const [, , OUT, PLY] = process.argv, v = G.V.cockpit, at = [0, v.piv], list = [], put = (l, p, rot = 0) => l.map(q => { const r = L.rad(rot), c = Math.cos(r), s = Math.sin(r), [x, y] = q.at; return { ...q, at: [p[0] + x * c - y * s, p[1] + x * s + y * c], rot: (q.rot || 0) + rot }; });
const add = (name, frame, env, parts, key = -135, dir) => { const old = {}; for (const k in env) { old[k] = process.env[k]; process.env[k] = env[k]; } G.plyFor(v); G.PLY.dir = dir || G.PLY.dir; const P = parts(); for (const k in env) { if (old[k] === undefined) delete process.env[k]; else process.env[k] = old[k]; }
  list.push({ dir: path.join(OUT, name), sc: { name, frame, scale: 2, samples: 96, parts: P, span: v.env[2], target: [0, -40], rig: { rig: 'film9', exposure: -5 }, keys: [key] } }); };
const C = [-392, 66, 784, 176], all = () => scene({ plate: 'ply', hands: false, crystal: false, batons: [] }), D = `${PLY}/d2`;
add('c1', C, { PLY_A: '0.35', ARM: '1.8,.55', ARM_G: '.4' }, all, -135, D); add('c2', C, { PLY_A: '0.15', ARM: '2.2,.55', ARM_G: '.4' }, all, -135, D); add('c3', C, { PLY_A: '0.35', PLY_L: '0.24', ARM: '1.5,.5', ARM_G: '.3' }, all, -135, D); add('c4', C, { PLY_A: '0.35', ARM: '2,.65', ARM_G: '.5' }, all, -135, `${PLY}/a2`); add('c5', C, { PLY_A: '0.35', ARM: '1.8,.55', ARM_G: '.25' }, all, -135, `${PLY}/d235`); add('c6', C, { PLY_A: '0.35', ARM: '1.8,.55', ARM_G: '.4' }, all, -110, D);
const W = [-60, 172, 120, 48], wheel = () => [...put(G.splitWheel(33), at), ...put(G.wheelPins(), at)];
add('p1', W, { PIN2: '.45', PIN_R: '0.18' }, wheel); add('p2', W, { PIN2: '.30', PIN_R: '0.30' }, wheel);
const R = [-40, 192, 80, 48]; add('r1', R, { STONE: '1' }, () => G.bar()); add('r2', R, { STONE: '.5' }, () => G.bar()); add('r3', R, { STONE: '.7', BOWL_R: '0.28' }, () => G.bar());
L.renderAll(list);
