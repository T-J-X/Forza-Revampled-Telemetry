// Writes the Blender jobs (params JSON of the hero script) for the r3 plate: one lit assembly, every part at its real z.
// usage: node scene.mjs <outdir for jobs> <outdir for renders>
import { writeFileSync, mkdirSync } from 'node:fs';
import * as C from './car.mjs';
const g = await import(process.env.GEO ? `./geo_${process.env.GEO}.mjs` : './geo.mjs');
import { Mesh, cast, sweep, turned } from './mesh.mjs';
const [JOBS, OUT] = process.argv.slice(2), t0 = Date.now(), { clamp, ss, smin } = g, PX = 0.01;
const M = (kind, name, color, rough, o = {}) => ({ kind, name, color, rough, ...o });
const mats = (lit) => [
  M('metal', 'alu', [0.84, 0.88, 0.95], 0.30, { finish: 'bead', grain: 1.2 }),
  M('metal', 'lip', [0.913, 0.922, 0.924], 0.15, { finish: 'polished' }),
  M('metal', 'ledge', [0.16, 0.165, 0.18], 0.34, { finish: 'linear', aniso: 0.85, grain: 0.8 }),
  M('dielectric', 'wall', [0.012, 0.012, 0.014], 0.75),
  M('metal', 'recess', [0.030, 0.030, 0.033], 0.46, { finish: 'bead', grain: 1.0 }),
  M('dielectric', 'floor', [0.010, 0.010, 0.011], 0.6, { spec: 0.25 }),
  M('metal', 'steel', [0.672, 0.637, 0.585], 0.21, { finish: 'polished' }),
  M('metal', 'satin', [0.672, 0.637, 0.585], 0.30, { finish: 'bead', grain: 1.0 }), // nuts and taps: Swagelok SS-400-6 product photo
  M('metal', 'blackti', [0.085, 0.086, 0.096], 0.36, { finish: 'bead', grain: 1.2 }),
  M('glass', 'glass', [0.985, 0.995, 1.0], 0.0, { ior: 1.47 }),
  lit ? M('emission', 'core', [1.0, 0.985, 0.96], 0.5, { emit_strength: 6.0 }) : M('dielectric', 'core', [0.05, 0.052, 0.056], 0.55),
  M('dielectric', 'clay', [0.52, 0.27, 0.15], 0.58, { spec: 0.38 }),
  M('dielectric', 'cglass', [0.004, 0.004, 0.005], 0.05, { coat: 1.0, coat_rough: 0.0 }),
  M('metal', 'ring', [0.16, 0.165, 0.175], 0.36, { finish: 'spun', aniso: 0.9, grain: 0.8 }),
  M('glass', 'lens', [0.98, 0.99, 1.0], 0.0, { ior: 1.77 }),
];
const zBody = 14, zRec = -8, zFloor = -16, parts = [];
const roll = (e, r, p = 2.4) => { const q = clamp(1 - e / r); return r * (1 - q ** p) ** (1 / p); };
// ---- one milled piece: rim, window flange and bottom rail ----
const crown = (x, y, e) => zBody - 7 + roll(e, 7) + 1.6 * ss(7, 16, e);
const LUGS = [[-431, -196], [431, -196], [-425, 211], [425, 211]];
if (g.FRAME !== false) {
parts.push(cast([-722, -311, 722, 241], 0.8, zRec - 6, g.dMetal, (x, y, d) => crown(x, y, d), () => 0, 1).part('body', ['alu', 'wall']));
// the window's lip: rolls over, a dark ledge, a bright land, then the hole
parts.push(cast([-456, -201, 456, 216], 0.5, zFloor - 1, (x, y) => Math.min(g.dPocket(x, y) + 0.4, -g.dHole(x, y)), (x, y) => { const t = clamp(g.dPocket(x, y) / g.LIP), u = Math.min(1, t / 0.52); return zBody - 7.2 - 5.6 * (1 - Math.sqrt(Math.max(0, 1 - u * u))) + 1.6 * ss(0.76, 0.88, t) - 3 * ss(0.90, 1, t); }, (x, y) => { const t = g.dPocket(x, y) / g.LIP; return t > 0.5 && t < 0.78 ? 1 : 0; }, 2).part('lip', ['lip', 'ledge', 'wall']));
var quad = (name, x0, y0, x1, y1, z, mat) => { const m = new Mesh(); const v = [m.vert(x0, y0, z), m.vert(x0, y1, z), m.vert(x1, y1, z), m.vert(x1, y0, z)]; m.face(v); return m.part(name, [mat], false); };
parts.push(cast([-716, -305, 716, 235], 4, null, (x, y) => Math.min(g.dOuter(x, y) - 4, g.sdRR(x, y, 0, 8, 449, 214, 20)), () => zRec, () => 0).part('recess', ['recess'], false));
parts.push(quad('floor', -470, -216, 470, 226, zFloor, 'floor'));
}
const lathe = (name, x, y, z, profile, mts, segs = 256) => ({ type: 'lathe', name, loc: [x * PX, -y * PX, z * PX], rot: 0, mats: mts, profile: profile.map(([r, h, m = 0, s = 0]) => [r * PX, h * PX, m, s]), segs });
const box = (name, cx, cy, w, h, ang, z, thick, bevel, mat) => { const c = Math.cos(ang), s = Math.sin(ang), P = [[-w / 2, -h / 2], [w / 2, -h / 2], [w / 2, h / 2], [-w / 2, h / 2]]; return { type: 'extrude', name, loc: [0, 0, z * PX], rot: 0, mats: [mat], outline: P.map(([a, b]) => [(cx + a * c - b * s) * PX, -(cy + a * s + b * c) * PX]), thick: thick * PX, bevel: bevel * PX }; };
if (g.FRAME !== false) for (const [k, [x, y]] of LUGS.entries()) { // cap screws that clamp the window
  parts.push(lathe(`screw${k}`, x, y, zBody + 1.2, [[0, 1.2, 1, 1], [3.1, 1.2, 1, 1], [3.1, 4.4, 1, 1], [3.6, 5, 0], [6.4, 5, 0], [7.2, 4.2, 0], [7.2, 0, 0, 1], [8.4, -0.4, 1]], ['steel', 'wall'], 64));
}
// ---- the turntable under the car ----
const [cx, cy] = g.CAR, T = g.TABLE;
if (T) parts.push(lathe('table', cx, cy, zFloor, [[T - 9, 0, 0, 1], [T - 8, 1.4, 0], [T + 7, 1.4, 0], [T + 8, 0, 0, 1]], ['ring'], 384));
if (T) parts.push(lathe('disc', cx, cy, zFloor, [[0, 0.25, 0], [T - 11, 0.25, 0], [T - 10.4, -0.4, 0]], ['floor'], 256));
if (T) for (let d = 0; d < 360; d += 10) { const a = d * Math.PI / 180, big = d % 30 === 0, l = big ? 12 : 7; parts.push(box(`tick${d}`, cx + (T - 0.5) * Math.sin(a), cy - (T - 0.5) * Math.cos(a), big ? 2.4 : 1.6, l, a, zFloor + 1.3, 1.0, 0.35, 'alu')); }
// ---- the clay car ----
const zc = zFloor + 1.0, K = g.CS, cb = (f) => (x, y) => f((x - cx) / K, (y - cy) / K), cz = (f) => (x, y) => zc + K * f((x - cx) / K, (y - cy) / K);
const box4 = (x0, y0, x1, y1) => [cx + x0 * K, cy + y0 * K, cx + x1 * K, cy + y1 * K];
const body = (x, y) => (Math.abs(y) < 120 && Math.abs(x) < C.halfW(y) ? C.inner(x, y) : -0.3);
const bodyH = (x, y) => C.height(x, y) + C.detail(x, y);
parts.push(cast(box4(-53, -121, 53, 121), 0.5, zc, cb((x, y) => Math.min(body(x, y), Math.max(-C.glass(x, y), body(x, y) <= 0 ? 1 : -99))), cz(bodyH), () => 0, 0).part('clay', ['clay']));
parts.push(cast(box4(-44, -105, 44, 90), 0.5, zc + 18 * K, cb((x, y) => Math.min(body(x, y), C.glass(x, y) - 0.25)), cz((x, y) => C.height(x, y) - 0.45), () => 0, 0).part('cglass', ['cglass']));
parts.push(cast(box4(-46, 100, 46, 119), 0.5, zc + K * C.WING.z - 1.5, cb(C.wingField), cz(C.wingZ), () => 0, 0).part('wing', ['clay']));
parts.push(cast(box4(-58, -34, -34, -22), 0.5, zc + 36 * K, cb(C.mirrorField), cz(C.mirrorZ), () => 0, 0).part('mirL', ['clay']));
parts.push(cast(box4(34, -34, 58, -22), 0.5, zc + 36 * K, cb(C.mirrorField), cz(C.mirrorZ), () => 0, 0).part('mirR', ['clay']));
for (const s of [-1, 1]) parts.push(box(`neck${s}`, cx + s * 21 * K, cy + 106 * K, 2.2 * K, 14 * K, 0, zc + 38 * K, 20 * K, 0.6, 'blackti'));
const nCar = parts.length;
// ---- the smoke manifold: glass, unions, taps, eleven nozzles, the plug at the limiter mark ----
const zT = 3, { TUBE: TB, TLEN } = g, st = []; for (let s = 0; s <= TLEN + 1e-6; s += (s > TB.lx - TB.r - TB.x0 - 14 && s < TB.lx - TB.r - TB.x0 + 1.6 * TB.r + 14 ? 2 : 8)) st.push(g.tubeAt(Math.min(s, TLEN))); st.push(g.tubeAt(TLEN));
parts.push(sweep(st, zT, TB.R, TB.bore, 36).part('glass', ['glass']));
parts.push(sweep(st, zT, TB.bore - 0.7, 0, 24).part('core', ['core']));
const TS = TB.R / 11, PS = g.PS ?? TS, NS = g.NS ?? 1;
const T3 = (name, x, y, dx, dy, prof, mat, sides = 40, smooth = true, k = TS) => parts.push(turned(x, y, zT, dx, dy, prof.map(([s, r]) => [s * k, r * k]), sides).part(name, [mat], smooth));
const union = (name, s, w = 13) => { const [x, y, tx, ty] = g.tubeAt(s); T3(name, x - tx * w * TS / 2, y - ty * w * TS / 2, tx, ty, [[0, 11.1], [0, 13.2], [0.8, 14], [w * 0.28, 14], [w * 0.34, 12.9], [w * 0.66, 12.9], [w * 0.72, 14], [w - 0.8, 14], [w, 13.2], [w, 11.1]], 'blackti'); };
for (const [i, s] of (g.UNIONS ?? [268, 1060, TLEN - 172]).entries()) union(`u${i}`, s);
T3('inlet', TB.x0 - 22 * TS, TB.y, 1, 0, [[0, 0], [0, 6.2], [1, 7], [9, 7], [10, 13], [11, 14], [23, 14], [24.5, 12.8], [24.5, 11.05]], 'steel');
const px = TB.lx; T3('ferrule', px, TB.y1 - 7 * TS, 0, 1, [[0, 11.05], [0, 13], [1, 14], [9.5, 14], [10.5, 13.2], [10.5, 10]], 'steel');
T3('plugBack', px, TB.y1 + 3 * TS, 0, 1, [[0, 0], [0, 9.6], [2, 9.6], [2, 0]], 'wall', 40, true, PS);
T3('plug', px, TB.y1 + 5 * TS, 0, 1, [[0, 0], [0, 11.2], [12, 11.2], [15, 10.6], [18, 8.8], [20, 6], [21, 0]], 'lens', 40, true, PS);
for (const [k, x] of g.NOZ.entries()) {
  const y0 = TB.y + TB.R - 3, y1 = g.TIP, Ln = (y1 - y0) / NS;
  T3(`tap${k}`, x, y0, 0, 1, [[0, 0], [0, 5.6], [6.5, 5.6], [7.3, 4.9], [7.3, 0]], 'satin', 28, true, NS);
  T3(`pipe${k}`, x, y0 + 5, 0, 1, [[0, 0], [0, 3.7], [Ln - 21, 3.7], [Ln - 8, 2.35], [Ln - 5.4, 2.1], [Ln - 5, 1.7], [Ln - 6.5, 1.2], [Ln - 6.5, 0]], 'steel', 28, true, NS);
  T3(`nut${k}`, x, g.FRAME === false ? y0 + 9 * NS : g.WT + 7.5, 0, 1, [[0, 0], [0, 7.7], [0.7, 8.4], [6.3, 8.4], [7.0, 7.6], [7.0, 0]], 'satin', 6, false, NS);
  T3(`collar${k}`, x, (g.FRAME === false ? y0 + 9 * NS : g.WT + 7.5) + 6.6 * NS, 0, 1, [[0, 0], [0, 6.9], [1.9, 6.9], [2.5, 6.2], [2.5, 0]], 'satin', 40, true, NS);
}
// ---- the light: hero rig (key at upper left), a soft surround, and the tunnel's strip lights for the car's glass ----
const D = Math.PI / 180, S = 1440 * PX, ctr = [0, 0.4, 0];
const light = (name, az, el, dist, a, b, power, color = [1, 1, 1]) => { const d = dist * S, e = el * D, z = az * D; return { name, loc: [ctr[0] + Math.cos(z) * Math.cos(e) * d, ctr[1] - Math.sin(z) * Math.cos(e) * d, Math.sin(e) * d], target: ctr, size: [a * S, b * S], energy: power * 10 * d * d, color }; };
const rig = (az, exposure) => ({ exposure, hdri: 0.08, hdri_rot: (az + 135) * D, lights: [
  light('key', az, 38, 2.2, 0.35, 0.35, 1.6, [1, 0.97, 0.92]), light('sky', az + 20, 76, 2.0, 1.6, 1.6, 0.14), light('sky2', az + 180, 64, 2.2, 0.6, 0.6, 0.06, [0.9, 0.95, 1]),
  light('rim', az + 180, 14, 1.8, 1.4, 0.08, 1.2, [0.85, 0.93, 1]), light('kick', az + 95, 18, 1.8, 1.0, 0.08, 0.6, [1, 0.9, 0.8]),
  ...[-90, 0, 90, 180].map((a) => light(`cyc${a}`, a, 30, 2.2, 1.3, 1.3, 0.30)),
  ...[20, 27, 34, 42, 51].map((el, i) => light(`strip${i}`, -90, el, 2.2, 1.9, 0.022, 0.07, [0.93, 0.97, 1])),
  ...[24, 36, 50].map((el, i) => light(`stripb${i}`, 90, el, 2.2, 1.9, 0.022, 0.05, [0.93, 0.97, 1])) ] });
const frame = (x, y, w, h, scale) => ({ type: 'ORTHO', res: [Math.round(w * scale), Math.round(h * scale)], centre: [(x + w / 2) * PX, -(y + h / 2) * PX], ortho_scale: Math.max(w, h) * PX });
const job = (name, o) => { mkdirSync(`${OUT}/${name}`, { recursive: true }); const s = JSON.stringify({ out: `${OUT}/${name}`, height_range: [-0.2, 0.6], ao_distance: 0.3, rigs: [rig(-135, -3)], samples: 96, passes: { beauty: true, swing: false }, ...o }); writeFileSync(`${JOBS}/${name}.json`, s); console.log(name, (s.length / 1e6).toFixed(1), 'MB'); };
mkdirSync(JOBS, { recursive: true });
const only = process.argv[4] || 'all', P = g.NAME === 'compact' ? 'k_' : '';
if (only !== 'lit') job(P ? 'k_plate' : 'a_plate', { frame: frame(...g.ENV, 2), materials: mats(false), parts });
if (only !== 'lit' && !P) job('b_car4x', { frame: frame(cx - 80, cy - 135, 160, 270, 5), materials: mats(false), parts: parts.slice(0, nCar), samples: 128 });
job(P ? 'k_lit' : 'c_lit', { frame: frame(...g.ENV, 2), materials: mats(true), parts, passes: { beauty: false, swing: false, emission: true }, rigs: [rig(-135, -3)] });
console.log('verts', parts.reduce((a, p) => a + (p.verts?.length || 0), 0), 'parts', parts.length, ((Date.now() - t0) / 1000).toFixed(1) + ' s');
