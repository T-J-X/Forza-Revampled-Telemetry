// Look test of the orchestrator's points 5 to 7 (carbon, pins, the ruby's bowl): every variant in one Blender launch. node look8.mjs <out dir> <ply dir>
import path from 'node:path'; import * as L from './lib.mjs'; import * as G from './geo4.mjs'; import { scene } from './all4.mjs';
const [, , OUT, PLY] = process.argv, v = G.V.cockpit, at = [0, v.piv], list = [], put = (l, p, rot = 0) => l.map(q => { const r = L.rad(rot), c = Math.cos(r), s = Math.sin(r), [x, y] = q.at; return { ...q, at: [p[0] + x * c - y * s, p[1] + x * s + y * c], rot: (q.rot || 0) + rot }; });
const add = (name, frame, env, parts, key = -135, dir) => { const old = {}; for (const k in env) { old[k] = process.env[k]; process.env[k] = env[k]; } G.plyFor(v); G.PLY.dir = dir || G.PLY.dir; const P = parts(); for (const k in env) { if (old[k] === undefined) delete process.env[k]; else process.env[k] = old[k]; }
  list.push({ dir: path.join(OUT, name), sc: { name, frame, scale: 2, samples: 96, parts: P, span: v.env[2], target: [0, -40], rig: { rig: 'film9', exposure: -5 }, keys: [key] } }); };
const C = [-392, 66, 784, 176], all = () => scene({ plate: 'ply', hands: false, crystal: false, batons: [] });
add('c1', C, { PLY_A: '0.62' }, all, -135, `${PLY}/a35`); add('c2', C, { PLY_A: '0.35' }, all, -135, `${PLY}/a35`); add('c3', C, { PLY_A: '0.35' }, all, -135, `${PLY}/c35`); add('c4', C, { PLY_A: '0.35' }, all, -135, `${PLY}/c50`);
add('c5', C, { PLY_A: '0.35', PLY_L: '0.20' }, all, -135, `${PLY}/c35`); add('c6', C, { PLY_A: '0.35' }, all, -160, `${PLY}/c35`); add('c7', C, { PLY_A: '0.35', PLY_R: '0.5' }, all, -135, `${PLY}/c35`); add('c8', C, { PLY_A: '0.35' }, all, -135, `${PLY}/c`);
const W = [-60, 172, 120, 48], wheel = () => [...put(G.splitWheel(33), at), ...put(G.wheelPins(), at)];
add('p1', W, { PIN_R: '0.30' }, wheel); add('p2', W, { PIN_R: '0.45' }, wheel);
const R = [-40, 192, 80, 48]; add('r1', R, { BOWL: '36,20' }, () => G.bar()); add('r2', R, { BOWL: '30,24', BOWL_R: '0.20' }, () => G.bar()); add('r3', R, { BOWL: '42,14', BOWL_R: '0.20' }, () => G.bar());
L.renderAll(list);
