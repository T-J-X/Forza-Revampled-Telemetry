// CPU preview of plate v3's casting: the recipe's own maths (tools/asset-forge/src/recipes/bionic_spaceframe.rs)
// in JS, shaded from its height field. A shape check, not the render. Also replays the geometry tests.
// Usage: node casting_preview.mjs <step px, 1 or 2> <out.png> [x0,y0,w,h in local px]
import fs from 'node:fs';
import zlib from 'node:zlib';
const STEP = Number(process.argv[2] ?? 1), OUT = process.argv[3], REGION = process.argv[4]?.split(',').map(Number);
const P = { webR: 4.2, webWaist: 0.95, webPow: 0.1, webBlend: 16, foot: 36, concave: 0.94, inset: 5, tip: 28, tipR: 0.05, open: 12, waist: 0.45, pow: 0.45, blend: 16, K: 1.5, ...JSON.parse(process.env.P ?? '{}') };
const { PI, hypot, sin, cos, min, max, abs, sqrt, exp, atan2, floor, ceil } = Math;
const TAU = 2 * PI, ENV = [-720, -320, 1440, 560], SKY = 44, FLOOR = -10, R0 = 176;
const lerp = (a, b, t) => a + (b - a) * t, clamp = (v, a, b) => max(a, min(b, v));
const smoothstep = (a, b, x) => { const t = clamp((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
const smin = (a, b, k) => { if (k <= 0) return min(a, b); const h = max(k - abs(a - b), 0) / k; return min(a, b) - h * h * h * k / 6; };
const pol = (r, d) => [r * cos(d * PI / 180), -r * sin(d * PI / 180)];
const spiral = (m, sg, t0, t1, n) => Array.from({ length: n + 1 }, (_, i) => { const t = lerp(t0, t1, i / n); return pol(R0 * exp(t), m * 45 + sg * t * 180 / PI); });
// ---- frame
const FINE = 96;
const PAD_X = 470, PAD_Y = 196, PAD_HALF = 94, PAD_BOLT = 105.5, PAD_R = 30, LAMPS = [[-285, 201], [-78, 201], [78, 201], [285, 201]];
const STROBE = [0, -R0], STROBE_R = 17, STROBE_LENS_R = 12, STROBE_BOSS = [20, 28], GEAR_R = 157, BORE_R = 168, HUB_TOP = 24, SOCKET_R = 31, SOCKET_RIM = 6.6;
const HEX_OUT = 144, HEX_IN = 125, HEX_BOLT = 139, BEAM_TOP = 30, LAMP_TOP = 20, PAD_TOP = 23, HEX_TOP = 22, BEAM_BOLT = 562, DIP = 2.5, RUNOUT = 6;
const r1 = R0 * exp(PI / 8), r2 = r1 * exp(PI / 8), nodes = [], byId = {};
const node = (id, at, r, z, top, kind) => { byId[id] = { id, at, r, z, top, kind, dirs: [] }; nodes.push(byId[id]); };
for (let m = 0; m < 8; m++) node('H' + m, pol(R0, m * 45), 10.5, 12, 27, 'Boss');
for (const [id, a] of [['FR', 22.5], ['FL', 157.5], ['RL', 202.5], ['RR', 337.5]]) node(id, pol(r1, a), 43, 12, 27, 'Tyre');
node('TF1', pol(r1, 67.5), 17, 14, 35, 'Foot'); node('TF2', pol(r1, 112.5), 17, 14, 35, 'Foot');
node('SPD', [-r2 - 4, 0], 0, 11, 0, 'Hex'); node('TIL', [r2 + 4, 0], 0, 11, 0, 'Hex');
node('BFL', [-505, -241], 15, 14, 35, 'Foot'); node('BFR', [505, -241], 15, 14, 35, 'Foot');
node('PADL', [-PAD_X, PAD_Y], 0, 11, 0, 'Pad'); node('PADR', [PAD_X, PAD_Y], 0, 11, 0, 'Pad');
node('BL', [-150, 200], 16, 10, 26, 'Foot'); node('BR', [150, 200], 16, 10, 26, 'Foot');
const members = [];
const link = (a, b, pts, ra, rb) => {
  const last = pts.length - 1; pts[0] = byId[a].at; pts[last] = byId[b].at;
  const dir = (from, st) => { let i = from, d = 0; while (i + st >= 0 && i + st < pts.length && d < 46) { i += st; d = hypot(pts[i][0] - pts[from][0], pts[i][1] - pts[from][1]); } return atan2(pts[i][1] - pts[from][1], pts[i][0] - pts[from][0]); };
  byId[a].dirs.push(dir(0, 1)); byId[b].dirs.push(dir(last, -1)); members.push({ a, b, pts, ra, rb });
};
for (const [a, b, m, sg] of [['H1', 'TF1', 1, 1], ['H2', 'TF1', 2, -1], ['H2', 'TF2', 2, 1], ['H3', 'TF2', 3, -1], ['H0', 'FR', 0, 1], ['H1', 'FR', 1, -1], ['H3', 'FL', 3, 1], ['H4', 'FL', 4, -1], ['H4', 'RL', 4, 1], ['H5', 'RL', 5, -1], ['H7', 'RR', 7, 1], ['H0', 'RR', 0, -1]]) link(a, b, spiral(m, sg, 0, PI / 8, FINE), 9, 8);
for (const [a, b, m, sg] of [['FR', 'TIL', 1, -1], ['RR', 'TIL', 7, 1], ['FL', 'SPD', 3, 1], ['RL', 'SPD', 5, -1]]) link(a, b, spiral(m, sg, PI / 8, PI / 4, FINE), 8, 7);
for (const [a, b, ra, rb, bow] of [['H5', 'BL', 8, 7, 0], ['H6', 'BL', 8, 7, 0], ['H6', 'BR', 8, 7, 0], ['H7', 'BR', 8, 7, 0], ['BL', 'PADL', 8, 7, 0], ['BR', 'PADR', 8, 7, 0], ['BL', 'BR', 6, 6, 0], ['RL', 'PADL', 8, 7, 0], ['RR', 'PADR', 8, 7, 0], ['SPD', 'BFL', 9, 10, 0], ['TIL', 'BFR', 9, 10, 0], ['TF1', 'BFR', 6, 6, 14], ['TF2', 'BFL', 6, 6, 14]]) {
  const p = byId[a].at, q = byId[b].at; link(a, b, Array.from({ length: FINE + 1 }, (_, s) => { const t = s / FINE; return [lerp(p[0], q[0], t), lerp(p[1], q[1], t) + bow * sin(PI * t)]; }), ra, rb);
}
const webs = () => { const out = []; for (const n of nodes.filter((n) => n.kind === 'Tyre' || n.kind === 'Foot')) {
  const d = [...n.dirs].sort((x, y) => x - y), l = n.r + (n.kind === 'Tyre' ? 32 : n.id.startsWith('BF') ? 49 : P.foot);
  for (let i = 0; i < d.length; i++) { let gap = d[(i + 1) % d.length] - d[i]; if (gap <= 0) gap += TAU; if (gap < 0.45 || gap > 2.4) continue;
    const on = (a, r) => [n.at[0] + cos(a) * r, n.at[1] + sin(a) * r], e = P.inset / l, half = cos(gap / 2 - e), m0 = l * min(0.8, P.concave * half), m = m0 < n.r + P.open ? 0.92 * n.r : m0, p = on(d[i] + e, l), q = on(d[i] + gap - e, l), c = on(d[i] + gap / 2, 2 * m - l * half);
    out.push(Array.from({ length: FINE + 1 }, (_, k) => { const t = k / FINE, u = (1 - t) ** 2, v = 2 * t * (1 - t), w = t * t; return [u * p[0] + v * c[0] + w * q[0], u * p[1] + v * c[1] + w * q[1], n.z - 1 - 2.5 * sin(PI * t) ** 2]; })); } } return out; };
const sag = (x) => 6 * (1 - (x / 600) ** 2);
// ---- outlines
const sdCore = (px, py, pts) => { const n = pts.length; if (n === 1) return hypot(px - pts[0][0], py - pts[0][1]); let d = Infinity, s = 1, j = n - 1;
  for (let i = 0; i < n; i++) { const ex = pts[j][0] - pts[i][0], ey = pts[j][1] - pts[i][1], wx = px - pts[i][0], wy = py - pts[i][1], h = clamp((wx * ex + wy * ey) / max(ex * ex + ey * ey, 1e-6), 0, 1);
    const a = wx - ex * h, b = wy - ey * h; d = min(d, a * a + b * b); const c1 = py >= pts[i][1], c2 = py < pts[j][1], c3 = ex * wy > ey * wx; if (n > 2 && ((c1 && c2 && c3) || (!c1 && !c2 && !c3))) s = -s; j = i; } return s * sqrt(d); };
const sd = (o, x, y) => sdCore(x, y, o.core) - o.r;
const bounds = (o, m) => { const xs = o.core.map((p) => p[0]), ys = o.core.map((p) => p[1]), g = o.r + m; return [min(...xs) - g, min(...ys) - g, max(...xs) + g, max(...ys) + g]; };
const bbox = (pts, m) => bounds({ core: pts, r: 0 }, m);
const hexagon = (c, r) => Array.from({ length: 6 }, (_, k) => [c[0] + r * cos(k * PI / 3), c[1] + r * sin(k * PI / 3)]);
const circle = (at, r) => ({ core: [at], r });
const stadium = (c, w, h) => { const half = (w - h) / 2; return { core: [[c[0] - half, c[1]], [c[0] + half, c[1]]], r: h / 2 }; };
const padPlate = (side) => { const x = side * PAD_X, r = 8, w = 80 - r, h = 23 - r; return { core: [[x - w, PAD_Y - h], [x + w, PAD_Y - h], [x + w, PAD_Y + h], [x - w, PAD_Y + h]], r }; };
const windows = Array.from({ length: 10 }, (_, i) => { const cx = -468 + i * 104, cy = -278 - sag(cx), [a0, b0] = i % 2 === 0 ? [26, 56] : [56, 26], k = 7 / 38, lean = k * (b0 - a0), side = k * hypot(38, b0 - a0), a = a0 + lean - side, b = b0 - lean - side, h = 12;
  return [[cx, cy], { core: [[cx - a, cy - h], [cx + a, cy - h], [cx + b, cy + h], [cx - b, cy + h]], r: 7 }]; });
const openings = [...windows.map(([, o], i) => ({ name: `window_${i}`, o, face: BEAM_TOP, w: 5, d: 5.5, fill: 'lens' })), ...LAMPS.map((c, i) => ({ name: `lamp_${i}`, o: stadium(c, 84, 30), face: LAMP_TOP, w: 3, d: 3.4, fill: 'lens' })),
  ...[-1, 1].map((s, i) => ({ name: `pad_${i}`, o: padPlate(s), face: PAD_TOP, w: 3, d: 3.4, fill: 'plate' })), ...['SPD', 'TIL'].map((id) => ({ name: `module_${id}`, o: { core: hexagon(byId[id].at, HEX_IN - 5 / cos(PI / 6)), r: 5 }, face: HEX_TOP, w: 4.4, d: 5, fill: 'clear' }))];
// ---- bodies
const mkTube = (pts, ra, rb, waist = P.waist, pow = P.pow) => { const s = [0]; for (let i = 1; i < pts.length; i++) s[i] = s[i - 1] + hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1], pts[i][2] - pts[i - 1][2]); return { pts, s, ra, rb, waist, pow, len: s.at(-1), widest: max(ra, rb) * (1 + waist), notches: [] }; };
const radius = (t, s) => { const u = clamp(s / max(t.len, 1e-3), 0, 1), tip = t.tip ? lerp(P.tipR, 1, smoothstep(0, t.tip, min(s, t.len - s))) : 1; return lerp(t.ra, t.rb, u) * (1 + t.waist * smoothstep(t.pow, 1, abs(2 * u - 1))) * tip; };
const over = (t, x, y) => { let best = Infinity, at = 0, z = 0; const P = t.pts; for (let i = 0; i < P.length - 1; i++) { const a = P[i], b = P[i + 1], e0 = b[0] - a[0], e1 = b[1] - a[1], w0 = x - a[0], w1 = y - a[1]; const h = clamp((w0 * e0 + w1 * e1) / max(e0 * e0 + e1 * e1, 1e-6), 0, 1), q0 = w0 - e0 * h, q1 = w1 - e1 * h, d2 = q0 * q0 + q1 * q1; if (d2 < best) { best = d2; at = lerp(t.s[i], t.s[i + 1], h); z = lerp(a[2], b[2], h); } }
  let notch = 0; for (const j of t.notches) notch = max(notch, 2.8 * (1 - smoothstep(1.3, 2.9, abs(at - j - 0.3)))); return [sqrt(best), z, radius(t, at) - notch]; };
const JOINTS = [['TF1', 'BFR', 70, 1], ['TF1', 'BFR', -86, -1], ['TF2', 'BFL', 70, 1], ['TF2', 'BFL', -86, -1], ['SPD', 'BFL', -86, -1], ['TIL', 'BFR', -86, -1], ['RL', 'PADL', 118, 1], ['RR', 'PADR', 118, 1], ['BL', 'PADL', 73, 1], ['BR', 'PADR', 73, 1], ['BL', 'BR', 134, 1], ['BL', 'BR', -134, -1], ['H1', 'TF1', 45, -1], ['H3', 'TF2', 45, -1]];
const tubes = members.map((m) => { const za = byId[m.a].z, zb = byId[m.b].z, last = m.pts.length - 1; return mkTube(m.pts.map((p, i) => [p[0], p[1], lerp(za, zb, i / last) - DIP * sin(PI * i / last)]), m.ra, m.rb); });
const joints = JOINTS.map(([a, b, at, side]) => { const k = members.findIndex((m) => m.a === a && m.b === b); if (k < 0) throw new Error(`no member ${a}-${b}`); const s = at < 0 ? tubes[k].len + at : at; return { k, s, side }; });
for (const j of joints) tubes[j.k].notches.push(j.s);
const bodies = [], cuts = [];
const push = (b) => bodies.push(b.kind === 'tube' ? b : { ...b, blend: min(16, b.blend * P.K) }), solid = (o, z, round, blend) => push({ kind: 'solid', o, z, round, blend, b: bounds(o, 0) }), boss = (at, r, z, round, blend) => solid(circle(at, r), z, round, blend);
const cut = (o, grow, face, hole) => cuts.push({ o, grow, face, hole, b: bounds(o, grow + RUNOUT) });
{ const arc = (k, y) => { const x = -583 + k * 1166 / 24; return [x, y - sag(x)]; }; const core = []; for (let k = 0; k <= 24; k++) core.push(arc(k, -300)); for (let k = 24; k >= 0; k--) core.push(arc(k, -256)); solid({ core, r: 12 }, [5, BEAM_TOP], 8, 0); }
push({ kind: 'ring', r: GEAR_R + 13, half: 13, z: [2, HUB_TOP], round: 7, blend: 0, b: [-184, -184, 184, 184] });
for (const t of tubes) push({ kind: 'tube', t, blend: P.blend, b: bbox(t.pts, max(t.ra, t.rb) * (1.05 + t.waist)) });
for (const p of webs()) push({ kind: 'tube', t: { ...mkTube(p, P.webR, P.webR, P.webWaist, P.webPow), tip: P.tip }, blend: P.webBlend, b: bbox(p, P.webR * (1.05 + P.webWaist)) });
for (const id of ['SPD', 'TIL']) { const at = byId[id].at, outer = hexagon(at, HEX_OUT); push({ kind: 'band', o: outer, near: 2, far: 18.5, z: [3, HEX_TOP], round: 6, blend: 12, b: bbox(outer, 1) }); for (const v of hexagon(at, HEX_BOLT)) boss(v, 11.5, [3, 26], 3.5, 8); }
for (const p of LAMPS) solid(stadium(p, 95, 41), [1, LAMP_TOP], 3.5, 8);
for (const side of [-1, 1]) { const at = [side * PAD_X, PAD_Y]; solid(stadium(at, 2 * (PAD_HALF + PAD_R), 2 * PAD_R), [1, PAD_TOP], 4, 12); for (const dx of [-PAD_BOLT, PAD_BOLT]) boss([at[0] + dx, at[1]], 17.5, [1, 27], 3.5, 4.67); }
const lug = (n) => { const k = n.kind === 'Boss' ? 1 + 2 / R0 : 1; return [n.at[0] * k, n.at[1] * k]; };
for (const n of nodes.filter((n) => n.r > 0)) { if (n.id === 'H2') boss(STROBE, STROBE_BOSS[0], [2, STROBE_BOSS[1]], 4, 9); else boss(lug(n), n.r, [1, n.top], n.kind === 'Tyre' ? 5 : 3.5, 10); }
for (const x of [-BEAM_BOLT, BEAM_BOLT]) boss([x, -278], 20, [5, 34], 4, 7);
const bolts = [];
for (const n of nodes.filter((n) => (n.kind === 'Boss' && n.id !== 'H2') || n.kind === 'Foot')) bolts.push({ at: lug(n), z: n.top, seat: n.r - 2, r: n.kind === 'Boss' ? 5 : 6.6, id: n.id });
for (const side of [-1, 1]) { for (const dx of [-PAD_BOLT, PAD_BOLT]) bolts.push({ at: [side * PAD_X + dx, PAD_Y], z: 27, seat: 15, r: 7.5 }); bolts.push({ at: [side * BEAM_BOLT, -278], z: 34, seat: 17.5, r: 9 }); }
for (const id of ['SPD', 'TIL']) for (const at of hexagon(byId[id].at, HEX_BOLT)) bolts.push({ at, z: 26, seat: 9, r: 4.7 });
for (const o of openings) cut(o.o, o.w, o.face, true);
for (const id of ['FL', 'FR', 'RL', 'RR']) cut(circle(byId[id].at, SOCKET_R), SOCKET_RIM, byId[id].top, true);
for (const b of bolts) cut(circle(b.at, b.seat), 0, b.z, false);
cut(circle(STROBE, STROBE_R), 0, STROBE_BOSS[1], false);
// ---- field
const CELL = 24, cols = ceil(ENV[2] / CELL), rowsC = ceil(ENV[3] / CELL), cells = Array.from({ length: cols * rowsC }, () => []);
bodies.forEach((b) => { for (let j = 0; j < rowsC; j++) for (let i = 0; i < cols; i++) { const x = ENV[0] + i * CELL, y = ENV[1] + j * CELL; if (b.b[0] < x + CELL + 16 && b.b[2] > x - 16 && b.b[1] < y + CELL + 16 && b.b[3] > y - 16) cells[j * cols + i].push(b); } });
const extruded = (flat, z, zz, round) => { const a = flat + round, b = abs(z - 0.5 * (zz[0] + zz[1])) - 0.5 * (zz[1] - zz[0]) + round; return min(max(a, b), 0) + hypot(max(a, 0), max(b, 0)) - round; };
const solve = (x, y) => {
  const i = min(floor(max((x - ENV[0]) / CELL, 0)), cols - 1), j = min(floor(max((y - ENV[1]) / CELL, 0)), rowsC - 1), col = cells[j * cols + i]; if (!col.length) return [1e3, 0];
  const flats = col.map((b) => b.kind === 'solid' ? sd(b.o, x, y) : b.kind === 'ring' ? abs(hypot(x, y) - b.r) - b.half : b.kind === 'band' ? abs(-sdCore(x, y, b.o) - 0.5 * (b.near + b.far)) - 0.5 * (b.far - b.near) : over(b.t, x, y));
  const at = (z) => { let d = 1e3; for (let k = 0; k < col.length; k++) { const b = col[k]; d = smin(d, b.kind === 'tube' ? hypot(flats[k][0], z - flats[k][1]) - flats[k][2] : extruded(flats[k], z, b.z, b.round), b.blend); } return d; };
  let low = Infinity, zl = 0; for (let k = 0; k <= 9; k++) { const d = at(k * 4); if (d < low) { low = d; zl = k * 4; } }
  if (abs(low) < 4) for (let w = 2; w > 0.05; w *= 0.5) for (const z of [zl - w, zl + w]) { const d = at(z); if (d < low) { low = d; zl = z; } }
  if (low >= 0) return [low, zl];
  let hi = SKY; for (let k = 0; k < 40; k++) { const d = at(hi); if (d < 0.002) return [low, hi]; hi = max(hi - d, zl); if (hi <= zl) return [low, zl]; }
  let lo = zl; for (let k = 0; k < 14; k++) { const mid = 0.5 * (lo + hi); if (at(mid) < 0) lo = mid; else hi = mid; } return [low, lo];
};
const holds = (b, x, y) => x >= b[0] && x <= b[2] && y >= b[1] && y <= b[3];
const inStrobe = (x, y) => STROBE_BOSS[0] - hypot(x - STROBE[0], y - STROBE[1]);
const solidAt = (x, y) => { const rho = hypot(x, y); let d = max(rho - BORE_R + 0.4, min(rho - GEAR_R, inStrobe(x, y))); for (const c of cuts) if (c.hole && holds(c.b, x, y)) d = min(d, sd(c.o, x, y) - c.grow + 0.4); return d; };
const machined = (x, y, top) => { const flat = (t, d, face) => lerp(min(t, face), t, smoothstep(0.3, RUNOUT, d)); let t = flat(top, max(hypot(x, y) - BORE_R, inStrobe(x, y) + 0.5), HUB_TOP); for (const c of cuts) if (holds(c.b, x, y)) t = flat(t, sd(c.o, x, y) - c.grow, c.face); return t; };
// ---- tests of the recipe that need numbers
let fails = 0; const check = (ok, msg) => { if (!ok) { fails++; console.log('FAIL', msg); } };
for (const s of [-1, 1]) for (const p of [[398, 178], [542, 178], [542, 214], [398, 214]]) check(sd(padPlate(1), ...p) < 0, `logo corner ${p}`);
for (const b of bolts.filter((b) => b.at[1] > 150 && b.at[0] > 300)) check(sd(padPlate(1), ...b.at) > b.seat + 3, `pad bolt ${b.at} ${sd(padPlate(1), ...b.at).toFixed(2)} vs ${b.seat + 3}`);
for (const [c, o] of windows) { const b = bounds(o, 0); check(abs(b[3] - b[1] - 38) < 1e-3, 'window height'); check(abs(sd(o, c[0] + 41, c[1])) < 1e-3 && abs(sd(o, c[0] - 41, c[1])) < 1e-3, `window side ${sd(o, c[0] + 41, c[1])}`);
  check(c[1] - 24 > -312 - sag(c[0]) + 8 && c[1] + 24 < -244 - sag(c[0]), 'window in beam'); for (const bo of bolts) check(sd(o, ...bo.at) - bo.seat > 5, `bolt ${bo.id} on window rim ${(sd(o, ...bo.at) - bo.seat).toFixed(2)}`); }
for (const b of bolts) check(hypot(b.at[0] - STROBE[0], b.at[1] - STROBE[1]) > STROBE_R + b.seat, `bolt ${b.id} on the strobe`);
{ const k = members.findIndex((m) => m.a === 'TF1' && m.b === 'BFR'), t = tubes[k]; let i = 1; while (i < t.pts.length - 1 && t.s[i] < 200) i++; const a = t.pts[i - 1], b = t.pts[i], l = t.s[i] - t.s[i - 1], f = (200 - t.s[i - 1]) / l, p = a.map((v, q) => lerp(v, b[q], f)), d = a.map((v, q) => (b[q] - v) / l), r = radius(t, 200);
  const top = solve(p[0], p[1])[1], n = [-d[1], d[0]], ins = solve(p[0] + n[0] * (r - 0.5), p[1] + n[1] * (r - 0.5))[0], out = solve(p[0] + n[0] * (r + 0.5), p[1] + n[1] * (r + 0.5))[0]; check(abs(top - p[2] - r) < 0.1, `lone member crest ${top} vs ${p[2] + r}`); check(ins < 0 && out > 0, `lone member edge ${ins} ${out}`); }
for (const j of joints) { const t = tubes[j.k]; let i = 1; while (i < t.pts.length - 1 && t.s[i] < j.s) i++; const a = t.pts[i - 1], b = t.pts[i], f = (j.s - t.s[i - 1]) / (t.s[i] - t.s[i - 1]), p = a.map((v, q) => lerp(v, b[q], f)), id = members[j.k].a + '-' + members[j.k].b;
  check(j.s > 20 && j.s < t.len - 20, `joint ${id} at ${j.s} of ${t.len}`); for (const n of nodes.filter((n) => n.r > 0)) check(hypot(p[0] - n.at[0], p[1] - n.at[1]) > n.r + 16, `joint ${id} inside ${n.id}`); for (const l of LAMPS) check(sd(stadium(l, 95, 41), p[0], p[1]) > 9, `joint ${id} at a lamp`); }
// ---- picture: height field with the milled edges, floors and simple bolts
const VIEW = REGION ?? ENV, nx = floor(VIEW[2] / STEP), ny = floor(VIEW[3] / STEP), H = new Float32Array(nx * ny).fill(-99), K = new Uint8Array(nx * ny);
const rimZ = (w, d, x) => { const st = [[0, -0.66 * d], [0.2 * w, -0.6 * d], [0.22 * w, -d], [0.46 * w, -0.96 * d]]; for (let k = 0; k <= 7; k++) { const a = k / 7 * PI / 2; st.push([w - 0.54 * w * cos(a), -0.9 * d * (1 - sin(a)) + 0.02]); } for (let i = 1; i < st.length; i++) if (x <= st[i][0]) { const t = (x - st[i - 1][0]) / max(st[i][0] - st[i - 1][0], 1e-6); return [lerp(st[i - 1][1], st[i][1], t), i <= 1 ? 2 : i <= 3 ? 3 : 1]; } return [0, 1]; };
const sockets = ['FL', 'FR', 'RL', 'RR'].map((id) => ({ o: circle(byId[id].at, SOCKET_R), face: byId[id].top, w: SOCKET_RIM, d: 7, fill: 'socket' }));
const t0 = Date.now(); let minX = 1e9, maxX = -1e9, minY = 1e9, maxY = -1e9, topMax = 0, inGear = 0;
for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) {
  const x = VIEW[0] + (i + 0.5) * STEP, y = VIEW[1] + (j + 0.5) * STEP, q = j * nx + i, [low, top] = solve(x, y), d = min(-low, solidAt(x, y));
  if (d > 0) { H[q] = machined(x, y, top); K[q] = 1; minX = min(minX, x); maxX = max(maxX, x); minY = min(minY, y); maxY = max(maxY, y); topMax = max(topMax, H[q]); if (hypot(x, y) < GEAR_R - 0.5) inGear++; }
  for (const o of [...openings, ...sockets]) { if (!holds(bounds(o.o, o.w), x, y)) continue; const s = sd(o.o, x, y); if (s <= 0) { if (o.fill !== 'clear') { H[q] = o.face - 0.66 * o.d - 1.4; K[q] = o.fill === 'lens' ? 4 : 5; } else { H[q] = -99; K[q] = 0; } } else if (s < o.w) { const [z, k] = rimZ(o.w, o.d, s); H[q] = o.face + z; K[q] = 5 + k; } }
  const rho = hypot(x, y); if (rho > GEAR_R && rho < BORE_R && inStrobe(x, y) < 0) { const u = rho - GEAR_R; H[q] = u < 6.8 ? 15 + 0.07 * u : u < 8 ? 14 : HUB_TOP - 9 * (1 - sin(clamp((u - 8) / 3, 0, 1) * PI / 2)); K[q] = u < 1.9 || u > 8 ? 6 : u < 6.8 ? 7 : 8; }
  for (const b of bolts) { const r = hypot(x - b.at[0], y - b.at[1]); if (r < b.seat) { const hr = b.r; H[q] = b.z + (r < hr * 0.9 ? 3.9 + 0.95 * hr : r < hr * 1.4 ? 3 : r < hr * 1.6 ? 2.2 : 0.9); K[q] = r < hr * 1.4 ? 9 : 10; } }
  { const r = hypot(x - STROBE[0], y - STROBE[1]); if (r < STROBE_LENS_R) { H[q] = STROBE_BOSS[1] + 1.8 - r * r * 0.02; K[q] = 4; } else if (r < STROBE_R) { H[q] = STROBE_BOSS[1] + 3; K[q] = 7; } }
}
check(minX > ENV[0] + 40 && maxX < ENV[0] + ENV[2] - 40, `x range ${minX}..${maxX}`); check(minY > ENV[1] && maxY < ENV[1] + ENV[3], `y range ${minY}..${maxY}`); check(topMax < SKY - 4, `top ${topMax}`); check(inGear === 0, `${inGear} px of metal in the gear window`);
console.log(`casting x ${minX}..${maxX}, y ${minY}..${maxY}, top ${topMax.toFixed(2)}; ${bodies.length} bodies, ${bolts.length} bolts; ${((Date.now() - t0) / 1000).toFixed(1)} s; ${fails ? fails + ' FAIL' : 'all checks pass'}`);
// Shading: a satin metal under the hero rig's idea (key upper left, broad sky, low rims), with cast shadow by marching to the key.
const F0 = { 1: [.84, .88, .95], 4: [.03, .03, .035], 5: [.075, .076, .082], 6: [.91, .92, .92], 7: [.72, .74, .78], 8: [.16, .165, .18], 9: [.62, .56, .45], 10: [.5, .51, .53] };
const ROUGH = { 1: .38, 4: .1, 5: .4, 6: .15, 7: .24, 8: .34, 9: .2, 10: .3 };
const norm = (v) => { const l = hypot(...v); return v.map((c) => c / l); }, dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const dirOf = (az, el) => { const a = az * PI / 180, e = el * PI / 180; return [cos(a) * cos(e), sin(a) * cos(e), sin(e)]; };
const key = dirOf(-135, 38), lights = [[key, 2.6, .06], [dirOf(-135, 76), .9, .5], [dirOf(45, 70), .5, .35], [dirOf(45, 25), .5, .15], ...[-90, 0, 90, 180].map((a) => [dirOf(a, 30), .3, .5])];
const buf = Buffer.alloc((nx * 3 + 1) * ny), enc = (v) => Math.round(255 * clamp(v <= .0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - .055, 0, 1));
const h = (i, j) => H[clamp(j, 0, ny - 1) * nx + clamp(i, 0, nx - 1)]; const lum = [];
for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) { const q = j * nx + i, k = K[q]; if (!k) continue; const z = H[q], e = (a) => a < -50 ? z - 6 : a;
  const n = norm([(e(h(i - 1, j)) - e(h(i + 1, j))) / (2 * STEP), (e(h(i, j - 1)) - e(h(i, j + 1))) / (2 * STEP), 1]);
  let sh = 1; for (let s = process.env.NOSHADOW ? 26 : 1; s < 26; s++) { const a = h(Math.round(i + key[0] / hypot(key[0], key[1]) * s * 1.5 / STEP), Math.round(j + key[1] / hypot(key[0], key[1]) * s * 1.5 / STEP)); if (a > z + s * 1.5 * Math.tan(38 * PI / 180) + .5) { sh = .15; break; } }
  const r2q = ROUGH[k] ** 2; let v = .03; lights.forEach(([L, p, size], li) => { const Hh = norm([L[0], L[1], L[2] + 1]), nh = max(dot(n, Hh), 0), a2 = (r2q + size * .35) ** 2, D = a2 / (PI * (nh * nh * (a2 - 1) + 1) ** 2); v += D * p * max(dot(n, L), 0) * .25 * (li === 0 ? sh : 1); });
  const c = F0[k].map((f) => f * v * .125); const Y = .2126 * c[0] + .7152 * c[1] + .0722 * c[2], Y2 = Y > .12 ? .12 + .18 * (1 - exp(-(Y - .12) / .18)) : Y; lum.push(Y2); for (let ch = 0; ch < 3; ch++) buf[j * (nx * 3 + 1) + 1 + i * 3 + ch] = enc(c[ch] * Y2 / max(Y, 1e-6)); }
lum.sort((a, b) => a - b); console.log('preview luminance p5/p50/p95', [.05, .5, .95].map((p) => lum[floor(p * lum.length)].toFixed(3)).join(' / '));
const T = Array.from({ length: 256 }, (_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; });
const crc = (b) => { let c = 0xffffffff; for (const x of b) c = T[(c ^ x) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
const chunk = (t, d) => { const l = Buffer.alloc(4), e = Buffer.alloc(4), body = Buffer.concat([Buffer.from(t), d]); l.writeUInt32BE(d.length); e.writeUInt32BE(crc(body)); return Buffer.concat([l, body, e]); };
const ih = Buffer.alloc(13); ih.writeUInt32BE(nx, 0); ih.writeUInt32BE(ny, 4); ih[8] = 8; ih[9] = 2;
fs.writeFileSync(OUT, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ih), chunk('IDAT', zlib.deflateSync(buf)), chunk('IEND', Buffer.alloc(0))]));
