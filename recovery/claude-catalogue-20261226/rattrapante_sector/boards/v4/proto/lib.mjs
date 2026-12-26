// RattrapanteSector plate v2 prototype: the geometry and material helpers, written so each one ports 1:1 to the Rust recipe
// (tools/asset-forge/src/recipes/rattrapante_sector.rs). Units: local 4K px, y down, z up; angles in degrees clockwise from 12.
import fs from 'node:fs'; import path from 'node:path'; import { spawnSync } from 'node:child_process';
export const REPO = 'C:/Users/Terry/Documents/fh6-worktrees/rattrapante_sector';
export const BLENDER = 'C:/Users/Terry/Documents/Dash_Tools/blender-5.3.0-windows-x64/blender.exe';
export const PX = 0.01;
const between = (s, a, b) => { const i = s.indexOf(a); if (i < 0) throw new Error('no ' + a); const j = s.indexOf(b, i + a.length); return s.slice(i + a.length, j); };
const HERO = between(fs.readFileSync(`${REPO}/tools/asset-forge/src/hero/bpy.rs`, 'utf8'), 'pub const HERO: &str = r#"', '"#;');
const PRELUDE = between(fs.readFileSync(`${REPO}/tools/asset-forge/src/recipes/mod.rs`, 'utf8'), 'pub const PRELUDE: &str = r#"', '"#;');

export const rad = d => d * Math.PI / 180, deg = r => r * 180 / Math.PI;
export const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
export const polar = (r, d) => [r * Math.sin(rad(d)), -r * Math.cos(rad(d))];
export const smin = (a, b, k) => { const h = clamp(0.5 + 0.5 * (b - a) / k, 0, 1); return b + (a - b) * h - k * h * (1 - h); };
export const smax = (a, b, k) => -smin(-a, -b, k);
export const ease = (a, b, x) => { const t = clamp((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
export const roundOver = (d, r) => { const u = clamp(r - d, 0, r); return Math.sqrt(Math.max(0, r * r - u * u)); };

// ---- materials (hero/mat.rs builders)
export const M = {
  metal: (name, color, rough, o = {}) => ({ kind: 'metal', name, color, rough, finish: 'polished', ...o }),
  polished: (name, color, rough = 0.15, o = {}) => ({ kind: 'metal', name, color, rough, finish: 'polished', ...o }),
  spun: (name, color, rough = 0.26, o = {}) => ({ kind: 'metal', name, color, rough, finish: 'spun', aniso: 0.9, grain: 0.8, ...o }),
  bead: (name, color, rough = 0.28, o = {}) => ({ kind: 'metal', name, color, rough, finish: 'bead', grain: 1.2, ...o }),
  brushed: (name, color, rough = 0.3, o = {}) => ({ kind: 'metal', name, color, rough, finish: 'linear', aniso: 0.85, grain: 0.8, ...o }),
  sunray: (name, color, rough = 0.17, o = {}) => ({ kind: 'metal', name, color, rough, finish: 'sunray', aniso: 0.95, grain: 0.7, ...o }),
  matte: (name, color, rough = 0.75, o = {}) => ({ kind: 'dielectric', name, color, rough, ...o }),
  enamel: (name, color, rough = 0.3, o = {}) => ({ kind: 'dielectric', name, color, rough, coat: 1, coat_rough: 0.04, sss: 0.15, ...o }),
  black: name => ({ kind: 'emission', name, color: [0, 0, 0], emit_strength: 0 }),
  jewel: (name, color, glow, radius, emit = [1, 1, 1]) => ({ kind: 'jewel', name, color, rough: 0.02, ior: 1.76, emit, emit_strength: glow, radius }),
  forged: (name, texture, tile, o = {}) => ({ kind: 'carbon', name, color: [0.018, 0.018, 0.02], rough: 0.42, tow: 10, texture, tile_px: tile, ...o }),
};

// ---- parts
export const mesh = (name, at, z, m, mats, rot = 0) => ({ name, at, z, rot, type: 'mesh', m, mats });
export const lathe = (name, at, z, profile, mats, rot = 0) => ({ name, at, z, rot, type: 'lathe', profile, mats });
export const extrude = (name, outline, z, thick, bevel, mat, at = [0, 0], rot = 0) => ({ name, at, z, rot, type: 'extrude', outline, thick, bevel, mats: [mat] });
// profile point: [r, z, mat, sharp]
export function dome(name, at, z, r, h, collar, mats) { // geom::dome: a dome of height h over a collar
  const pts = [[r, 0, 1, true], [r, collar, 1, true]]; const n = 12;
  for (let i = 1; i <= n; i++) { const a = (i / n) * Math.PI / 2; pts.push([r * Math.cos(a), collar + h * Math.sin(a), 0, false]); }
  pts[pts.length - 1][0] = 0; return lathe(name, at, z, pts, mats);
}
export function polyRing(name, at, z, pts, mats) { return lathe(name, at, z, pts, mats); }

/** A profile [[r, z, mat, sharp]...] (a closed section: the last point back to the first is the underside) swept from a0 to a1
 * degrees round the origin, its two ends chamfered `ch` px at 45 degrees in `cap` (0 = a square cut). */
export function sweep(profile, a0, a1, steps, cap, bottom, ch = 0) {
  const n = profile.length, cols = [], colIn = [], colOut = [];
  profile.forEach((p, i) => { cols.push([p[0], p[1]]); colIn.push(cols.length - 1); if (p[3] && i > 0 && i + 1 < n) cols.push([p[0], p[1]]); colOut.push(cols.length - 1); });
  cols.push([profile[n - 1][0], profile[n - 1][1]]); const ca = cols.length - 1; cols.push([profile[0][0], profile[0][1]]); const cb = cols.length - 1;
  const nc = cols.length, top = Math.max(...profile.map(p => p[1])), rm = profile[0][0];
  // stations: the plain ones plus five inside each chamfer
  const st = []; const da = deg(ch / rm);
  if (ch > 0) for (let k = 0; k < 6; k++) st.push(a0 + da * k / 6);
  for (let k = 0; k <= steps; k++) st.push(a0 + da + (a1 - a0 - 2 * da) * k / steps);
  if (ch > 0) for (let k = 5; k >= 0; k--) st.push(a1 - da * k / 6);
  const lim = a => ch > 0 ? top - ch + Math.min(ch, Math.min(a - a0, a1 - a) * Math.PI / 180 * rm) : top;
  const verts = [], faces = [], mats = [];
  for (const a of st) for (const [r, z] of cols) { const p = polar(r, a); verts.push([p[0], p[1], Math.min(z, lim(a))]); }
  const at = (k, c) => k * nc + c;
  for (let k = 0; k + 1 < st.length; k++) {
    const l = lim((st[k] + st[k + 1]) / 2);
    for (let i = 0; i + 1 < n; i++) { const c0 = colOut[i], c1 = colIn[i + 1]; faces.push([at(k, c0), at(k + 1, c0), at(k + 1, c1), at(k, c1)]); mats.push(ch > 0 && l < top - 1e-4 && (profile[i][1] + profile[i + 1][1]) / 2 > l ? cap : profile[i][2]); }
    faces.push([at(k, ca), at(k + 1, ca), at(k + 1, cb), at(k, cb)]); mats.push(bottom);
  }
  for (const a of [a0, a1]) { const base = verts.length; for (const p of profile) { const q = polar(p[0], a); verts.push([q[0], q[1], Math.min(p[1], lim(a))]); } faces.push(profile.map((_, i) => base + i)); mats.push(cap); }
  return { verts, faces, mats, smooth: true };
}

/** A sculpted body: where field(x, y) (px to the border, positive inside) is positive, its top at height(x, y, d), its border
 * walled down to `floor`, slot(x, y, d) per cell; walls take slot 2. (bugatti_tourbillon.rs `cast`.) */
export function cast(bounds, step, floor, field, height, slot) {
  const [x0, y0, x1, y1] = bounds, nx = Math.ceil((x1 - x0) / step), ny = Math.ceil((y1 - y0) / step);
  const d = new Float32Array((nx + 1) * (ny + 1)), id = (i, j) => j * (nx + 1) + i;
  for (let j = 0; j <= ny; j++) for (let i = 0; i <= nx; i++) d[id(i, j)] = field(x0 + i * step, y0 + j * step);
  const verts = [], faces = [], mats = [], index = new Map(), walls = new Map(), N = (nx + 1) * (ny + 1);
  const C = [[0, 0], [1, 0], [1, 1], [0, 1]];
  for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) {
    const c = C.map(([a, b]) => [i + a, j + b]); if (c.every(([a, b]) => d[id(a, b)] <= 0)) continue;
    const poly = [];
    for (let k = 0; k < 4; k++) {
      const p = c[k], q = c[(k + 1) % 4], ip = id(...p), iq = id(...q), dp = d[ip], dq = d[iq];
      const pp = [x0 + p[0] * step, y0 + p[1] * step], pq = [x0 + q[0] * step, y0 + q[1] * step];
      if (dp > 0) { let v = index.get(ip * N + ip); if (v === undefined) { verts.push([pp[0], pp[1], height(pp[0], pp[1], dp)]); v = verts.length - 1; index.set(ip * N + ip, v); } poly.push([v, false]); }
      if ((dp > 0) !== (dq > 0)) { const t = clamp(dp / (dp - dq), 0, 1), x = pp[0] + (pq[0] - pp[0]) * t, y = pp[1] + (pq[1] - pp[1]) * t, key = Math.min(ip, iq) * N + Math.max(ip, iq);
        let v = index.get(key); if (v === undefined) { verts.push([x, y, height(x, y, 0)]); v = verts.length - 1; index.set(key, v); } poly.push([v, true]); }
    }
    if (poly.length < 3) continue;
    const mx = x0 + (i + 0.5) * step, my = y0 + (j + 0.5) * step, m = slot(mx, my, Math.max(0, field(mx, my)));
    for (let k = 0; k < poly.length; k++) { const a = poly[k], b = poly[(k + 1) % poly.length]; if (a[1] && b[1]) {
      const down = v => { let w = walls.get(v); if (!w) { const [x, y, z] = verts[v]; verts.push([x, y, z]); verts.push([x, y, floor]); w = [verts.length - 2, verts.length - 1]; walls.set(v, w); } return w; };
      const [ta, wa] = down(a[0]), [tb, wb] = down(b[0]); faces.push([ta, tb, wb, wa]); mats.push(2); } }
    faces.push(poly.slice().reverse().map(v => v[0])); mats.push(m);
  }
  return { verts, faces, mats, smooth: true };
}
export const turned = (m, d) => { const s = Math.sin(rad(d)), c = Math.cos(rad(d)); return { ...m, verts: m.verts.map(([x, y, z]) => [x * c - y * s, x * s + y * c, z]) }; };
export const moved = (m, d) => ({ ...m, verts: m.verts.map(([x, y, z]) => [x + d[0], y + d[1], z]) });
export function joined(list) { const o = { verts: [], faces: [], mats: [], smooth: list[0].smooth }; for (const m of list) { const b = o.verts.length; for (const v of m.verts) o.verts.push(v); for (const f of m.faces) o.faces.push(f.map(i => i + b)); for (const x of m.mats) o.mats.push(x); } return o; }

/** A flat-topped faceted bar along -y from r0 to r1, `w` wide: walls to `wall`, a chamfer of `ch` px all round up to `h`, flat top.
 * Slots: 0 top, 1 chamfers, 2 walls and underside. Flat shaded, so every facet flashes on its own. */
export function facetBar(r0, r1, w, wall, h, ch, chEnd = ch) {
  const hw = w / 2, tw = hw - ch;
  const v = [[-hw, -r0, 0], [hw, -r0, 0], [hw, -r1, 0], [-hw, -r1, 0], [-hw, -r0, wall], [hw, -r0, wall], [hw, -r1, wall], [-hw, -r1, wall],
    [-tw, -(r0 + chEnd), h], [tw, -(r0 + chEnd), h], [tw, -(r1 - chEnd), h], [-tw, -(r1 - chEnd), h]];
  const f = [[8, 9, 10, 11], [4, 8, 11, 7], [5, 6, 10, 9], [4, 5, 9, 8], [7, 11, 10, 6], [0, 3, 7, 4], [1, 5, 6, 2], [0, 4, 5, 1], [3, 2, 6, 7], [0, 1, 2, 3]];
  return { verts: v, faces: f, mats: [0, 1, 1, 1, 1, 2, 2, 2, 2, 2], smooth: false };
}

/** Teeth of pitch `p` degrees on an arc rim from r_root to r_tip between a0 and a1, `z0` to `z1` tall, with a small top chamfer. */
export function teethArc(rIn, rRoot, rTip, p, a0, a1, z0, z1) {
  const prof = [[-0.5, 0], [-0.30, 0], [-0.19, 0.78], [-0.10, 1], [0.10, 1], [0.19, 0.78], [0.30, 0]], out = [];
  const n0 = Math.round(a0 / p), n1 = Math.round(a1 / p);
  for (let i = n0; i <= n1; i++) for (const [fa, fr] of prof) out.push([rRoot + (rTip - rRoot) * fr, (i + fa) * p]);
  const n = out.length, verts = [], faces = [], mats = [];
  for (const [r, a] of out) { const q = polar(r, a); verts.push([q[0], q[1], z1]); }
  for (const [, a] of out) { const q = polar(rIn, a); verts.push([q[0], q[1], z1]); }
  for (const [r, a] of out) { const q = polar(r, a); verts.push([q[0], q[1], z0]); }
  for (let k = 0; k + 1 < n; k++) { faces.push([k, k + 1, n + k + 1, n + k]); mats.push(0); faces.push([2 * n + k, 2 * n + k + 1, k + 1, k]); mats.push(1); }
  return { verts, faces, mats, smooth: false };
}

// ---- lights (hero/rig.rs)
const lightJson = (l, t, z) => { const a = rad(l.az), e = rad(l.el), d = l.dist * PX; const p = [Math.cos(a) * Math.cos(e) * d, -Math.sin(a) * Math.cos(e) * d, Math.sin(e) * d];
  return { name: l.name, loc: [t[0] * PX + p[0], -t[1] * PX + p[1], z * PX + p[2]], target: [t[0] * PX, -t[1] * PX, z * PX], size: l.size.map(v => v * PX), energy: l.power * 10 * d * d, color: l.color || [1, 1, 1], strip: !!l.strip }; };
/** A light list relative to the key's azimuth: [name, d az, el, dist, w, h, power, colour, strip] in spans. */
export const RIGS = {
  // the dash's studio: a ring of five strips, warm and bright at the key, cool and dim across from it, so every polished chamfer finds one; the flats see only a dim sheet off to one side
  studio: [['key', 0, 38, 2.2, .35, .35, .8, [1, .97, .92]], ['ring0', 5, 32, 1.7, 1.2, .30, .55, [1, .98, .94], 1], ['ring1', 78, 32, 1.7, 1.0, .20, .22, [1, .97, .92], 1], ['ring2', 150, 31, 1.7, .9, .14, .13, [.88, .94, 1], 1], ['ring3', 215, 31, 1.7, .9, .14, .17, [.84, .92, 1], 1], ['ring5', 45, 32, 1.7, .9, .20, .22, [1, .98, .95], 1], ['ring4', 293, 32, 1.7, 1.5, .18, .27, [.94, .97, 1], 1], ['sky', [-.30, -.40], 1.3, .9, .7, .30, [1, .99, .97]], ['low', [.1, .30], 1.5, .7, .3, .02, [1, .97, .93]]],
  // film5 begin: three narrow strips on the side where every baton and hand of the fan has its lit facet (260 to 335 from the key), so each bent facet runs from bright to dark; a weak wide one on the other side (80 to 155), a small sheet up left for the flats, a small low one that lies on the lacquered track as a sheen
  film5: [['key', 0, 38, 2.2, .35, .35, .8, [1, .97, .92]], ['ring0', 5, 32, 1.7, 1.0, .42, .75, [1, .98, .94], 1], ['ring4', 263, 30.5, 1.7, 0.417, .28, 0.17, [1, .985, .96], 1], ['ring6', 304, 30.5, 1.7, 0.478, .28, 0.19, [1, .985, .96], 1], ['ring7', 334, 30.5, 1.7, 0.297, .28, 0.08, [1, .985, .96], 1], ['ring1', 118, 31, 1.7, 1.7, .14, .09, [.92, .96, 1], 1], ['ring5', 45, 32, 1.7, .8, .16, .11, [1, .98, .95], 1], ['ring3', 207, 31, 1.7, 1.1, .14, .08, [.86, .93, 1], 1], ['sky', [-.32, -.20], 1.3, .35, .30, .32, [1, .99, .97]], ['low', [-.22, .26], 1.3, .16, .16, .04, [.94, .97, 1]]],
  film7: [['key', 0, 38, 2.2, .35, .35, .8, [1, .97, .92]], ['ring0', 5, 32, 1.7, 1.0, .42, .75, [1, .98, .94], 1], ['ring4', 263, 30.5, 1.7, 0.417, .28, 0.17, [1, .985, .96], 1], ['ring6', 304, 30.5, 1.7, 0.478, .28, 0.19, [1, .985, .96], 1], ['ring7', 334, 30.5, 1.7, 0.297, .28, 0.08, [1, .985, .96], 1], ['ring1', 118, 31, 1.7, 1.7, .14, .09, [.92, .96, 1], 1], ['ring5', 45, 32, 1.7, .8, .16, .11, [1, .98, .95], 1], ['ring3', 208, 26, 1.7, 1.51, .24, .27, [.95, .975, 1], 1], ['sky', [-.32, -.20], 1.3, .35, .30, .32, [1, .99, .97]], ['low', [-.22, .26], 1.3, .16, .16, .04, [.94, .97, 1]]],
  film8: [['key', 0, 38, 2.2, .35, .35, .8, [1, .97, .92]], ['ring0', 5, 32, 1.7, 1.0, .42, .75, [1, .98, .94], 1], ['ring4', 263, 30.5, 1.7, 0.417, .28, 0.17, [1, .985, .96], 1], ['ring6', 304, 30.5, 1.7, 0.478, .28, 0.19, [1, .985, .96], 1], ['ring7', 334, 30.5, 1.7, 0.297, .28, 0.08, [1, .985, .96], 1], ['ring1', 118, 31, 1.7, 1.7, .14, .09, [.92, .96, 1], 1], ['ring5', 45, 32, 1.7, .8, .16, .11, [1, .98, .95], 1], ['ring3', 206, 25, 1.7, 1.3, .20, .13, [.95, .975, 1], 1], ['sky', [-.32, -.20], 1.3, .35, .30, .32, [1, .99, .97]], ['low', [-.22, .26], 1.3, .16, .16, .04, [.94, .97, 1]]],
  film9: [['key', 0, 38, 2.2, .35, .35, .8, [1, .97, .92]], ['ring0', 5, 32, 1.7, 1.0, .42, .75, [1, .98, .94], 1], ['ring4', 263, 30.5, 1.7, 0.417, .28, 0.17, [1, .985, .96], 1], ['ring6', 304, 30.5, 1.7, 0.478, .28, 0.19, [1, .985, .96], 1], ['ring7', 334, 30.5, 1.7, 0.297, .28, 0.08, [1, .985, .96], 1], ['ring1', 118, 31, 1.7, 1.7, .14, .09, [.92, .96, 1], 1], ['ring5', 45, 32, 1.7, .8, .16, .11, [1, .98, .95], 1], ['ring3', 212, 25, 1.7, 1.5, .20, .15, [.95, .975, 1], 1], ['sky', [-.32, -.20], 1.3, .35, .30, .32, [1, .99, .97]], ['low', [-.22, .26], 1.3, .16, .16, .04, [.94, .97, 1]]],
  // the gold markers' own light: their left facet looks at 235..360 degrees from the key, the right one at 55..180, the small inner end at 150..270 (lower)
  marks: [['key', 0, 38, 2.2, .35, .35, .8, [1, .97, .92]], ['lit0', 250, 33, 1.7, 1.24, .34, .10, [1, .985, .96], 1], ['lit1', 290, 33, 1.7, 1.24, .34, .17, [1, .985, .96], 1], ['lit2', 330, 33, 1.7, 1.24, .34, .22, [1, .985, .96], 1], ['lit3', 8, 33, 1.7, 1.0, .34, .14, [1, .98, .94], 1], ['end0', 168, 10, 1.7, 1.5, .20, .36, [1, .985, .96], 1], ['end1', 215, 10, 1.7, 1.5, .20, .36, [1, .985, .96], 1], ['end2', 262, 10, 1.7, 1.5, .20, .36, [1, .985, .96], 1], ['dark', 112, 33, 1.7, 2.0, .30, .02, [.95, .975, 1], 1]],
  film6: [['key', 0, 38, 2.2, .35, .35, .8, [1, .97, .92]], ['ring0', 5, 32, 1.7, 1.0, .42, .75, [1, .98, .94], 1], ['ring4', 263, 30.5, 1.7, 0.417, .28, 0.23, [1, .985, .96], 1], ['ring6', 304, 30.5, 1.7, 0.478, .28, 0.257, [1, .985, .96], 1], ['ring7', 334, 30.5, 1.7, 0.297, .28, 0.108, [1, .985, .96], 1], ['ring1', 118, 31, 1.7, 1.7, .14, .09, [.92, .96, 1], 1], ['ring5', 45, 32, 1.7, .8, .16, .11, [1, .98, .95], 1], ['ring3', 207, 31, 1.7, 1.1, .14, .08, [.86, .93, 1], 1], ['sky', [-.32, -.14], 1.3, .28, .22, .26, [1, .99, .97]], ['low', [-.22, .26], 1.3, .16, .16, .04, [.94, .97, 1]]],
  // film5 end
  // the look test of 2026-12-22, 12:25: a small bright sheet for the flats, three strips with dark between them for the edges
  film1: [['key', 0, 38, 2.2, .35, .35, .8, [1, .97, .92]], ['ring0', 4, 32, 1.7, .7, .30, .60, [1, .98, .94], 1], ['ring1', 82, 32, 1.7, .3, .20, .16, [1, .97, .92], 1], ['ring2', 152, 31, 1.7, .5, .10, .06, [.88, .94, 1], 1], ['ring4', 288, 32, 1.7, .7, .16, .24, [.90, .95, 1], 1], ['sky', [-.24, -.24], 1.3, .40, .40, .50, [1, .99, .97]]],
  film2: [['key', 0, 38, 2.2, .35, .35, 1.2, [1, .97, .92]], ['ring0', 4, 32, 1.7, .5, .30, .45, [1, .98, .94], 1], ['ring1', 82, 32, 1.7, .24, .20, .20, [1, .97, .92], 1], ['ring4', 288, 32, 1.7, .45, .20, .24, [.90, .95, 1], 1], ['sky', [-.12, -.16], 1.3, .30, .30, .40, [1, .99, .97]]],
  film3: [['key', 0, 38, 2.2, .35, .35, .8, [1, .97, .92]], ['ring0', 4, 32, 1.7, .9, .42, .85, [1, .98, .94], 1], ['ring1', 84, 32, 1.7, .4, .30, .28, [1, .97, .92], 1], ['ring2', 155, 31, 1.7, .4, .12, .06, [.88, .94, 1], 1], ['ring4', 285, 32, 1.7, .8, .30, .50, [.90, .95, 1], 1], ['sky', [-.30, -.20], 1.3, .50, .30, .60, [1, .99, .97]]],
  film4: [['key', 0, 38, 2.2, .35, .35, .8, [1, .97, .92]], ['ring0', 4, 32, 1.7, .7, .30, .60, [1, .98, .94], 1], ['ring1', 82, 32, 1.7, .3, .20, .16, [1, .97, .92], 1], ['ring2', 152, 31, 1.7, .5, .10, .06, [.88, .94, 1], 1], ['ring4', 288, 32, 1.7, .7, .16, .24, [.90, .95, 1], 1], ['sky', [-.24, -.14], 1.2, .26, .26, .45, [1, .99, .97]], ['low', [.10, .26], 1.3, .30, .30, .16, [.94, .97, 1]]],
  // few sources with dark between them: a bright window on the key's side, an overhead sheet that every flat mirrors, two thin strips opposite
  window: [['key', 0, 38, 2.2, .35, .35, 1.6, [1, .97, .92]], ['window', 8, 33, 1.6, .7, .7, .55, [1, .985, .96]], ['sky', 20, 74, 1.4, 1.1, 1.1, .30, [1, .99, .97]], ['rim', 180, 26, 1.8, 1.4, .12, .30, [.85, .93, 1], 1], ['kick', 95, 28, 1.8, 1.0, .12, .25, [1, .9, .8], 1], ['low', -100, 30, 1.8, .3, .3, .15, [.95, .97, 1]]],
  dark: [['key', 0, 38, 2.2, .35, .35, 1.6, [1, .97, .92]], ['window', 6, 32, 1.6, .42, .42, .42, [1, .985, .96]], ['sky', 24, 76, 1.4, .9, .9, .16, [1, .99, .97]], ['rim', 180, 26, 1.8, 1.4, .07, .22, [.85, .93, 1], 1], ['kick', 95, 28, 1.8, .8, .07, .18, [1, .9, .8], 1]],
  pair: [['key', 0, 38, 2.2, .35, .35, 1.6, [1, .97, .92]], ['window', 4, 32, 1.6, .5, .5, .48, [1, .985, .96]], ['window2', 92, 30, 1.7, .32, .32, .22, [.92, .96, 1]], ['sky', 20, 74, 1.4, 1.1, 1.1, .24, [1, .99, .97]], ['rim', 180, 26, 1.8, 1.4, .10, .28, [.85, .93, 1], 1], ['low', -120, 28, 1.8, .24, .24, .12, [1, .92, .84]]],
  soft: [['key', 0, 38, 2.2, .35, .35, 1.0, [1, .97, .92]], ['window', 8, 36, 1.5, 1.0, .5, .60, [1, .985, .96], 1], ['sky', 30, 72, 1.3, .8, .8, .26, [1, .99, .97]], ['rim', 180, 22, 1.8, 1.4, .16, .40, [.85, .93, 1], 1], ['kick', 95, 28, 1.8, 1.0, .16, .30, [1, .9, .8], 1]],
};
/** An overhead panel given by where its reflection lies on a flat face: [name, [x, y] from the target in spans at the rest key, height, w, h, power, colour]; it turns with the key. */
export function panel([name, [x, y], hgt, w, h, power, color], az) { const r = Math.hypot(x, y) || 1e-3; return [name, deg(Math.atan2(y, x)) + 135, deg(Math.atan2(hgt, r)), Math.hypot(r, hgt), w, h, power, color]; }
export function heroRig(span, az, t, o = {}) {
  const s = Math.max(100, span), L = (o.lights || RIGS[o.rig ?? 'window']).map(q => Array.isArray(q[1]) ? panel(q, az) : q).map(([name, da, el, dist, w, h, power, color, strip]) => ({ name, az: az + da, el, dist: dist * s, size: [w * s, h * s], power: power * ((o.gain || {})[name] ?? 1), color, strip: !!strip }));
  return { lights: L.map(l => lightJson(l, t, 0)), hdri: o.hdri ?? 0.05, hdri_rot: rad(az), exposure: o.exposure ?? -3 };
}

/** Renders a scene: { name, frame: [x, y, w, h], scale, samples, parts, mats: {name: mat}, rig: opts, keys, emission }. */
export function write(sc, outDir) {
  fs.mkdirSync(outDir, { recursive: true }); const [fx, fy, fw, fh] = sc.frame, scale = sc.scale || 1, res = [Math.round(fw * scale), Math.round(fh * scale)];
  const c = [fx + fw / 2, fy + fh / 2], keys = sc.keys || [-135], seen = new Map();
  const parts = sc.parts.map(p => { const mats = p.mats.map(m => { if (!seen.has(m.name)) seen.set(m.name, m); return m.name; });
    const base = { name: p.name, loc: [p.at[0] * PX, -p.at[1] * PX, p.z * PX], rot: -rad(p.rot || 0), mats, type: p.type };
    if (p.type === 'mesh') return { ...base, verts: p.m.verts.map(([x, y, z]) => [+(x * PX).toFixed(6), +(-y * PX).toFixed(6), +(z * PX).toFixed(6)]), faces: p.m.faces, fmats: p.m.mats, smooth: p.m.smooth };
    if (p.type === 'lathe') return { ...base, profile: p.profile.map(([r, z, m, s]) => [r * PX, z * PX, m, !!s]), segs: Math.max(...p.profile.map(q => q[0])) > 400 ? 512 : 192 };
    const er = rad(p.rot || 0), ec = Math.cos(er), es = Math.sin(er); return { ...base, loc: [0, 0, p.z * PX], rot: 0, outline: p.outline.map(([x, y]) => [(x * ec - y * es + p.at[0]) * PX, -(x * es + y * ec + p.at[1]) * PX]), thick: p.thick * PX, bevel: p.bevel * PX }; });
  const span = sc.span || Math.max(fw, fh);
  const j = { out: path.resolve(outDir), frame: { type: 'ORTHO', res, centre: [c[0] * PX, -c[1] * PX], ortho_scale: res[0] / scale * PX }, rigs: sc.rigs ? sc.rigs.map(o => heroRig(span, o.az ?? -135, sc.target || c, o)) : keys.map(k => heroRig(span, k, sc.target || c, sc.rig)), materials: [...seen.values()], parts,
    samples: sc.samples || 64, passes: { beauty: sc.beauty !== false, swing: keys.length > 1 || !!sc.rigs, data: false, ao: false, rmh: false, emission: !!sc.emission }, height_range: [-0.4, 0.4], ao_distance: 0.3 };
  const py = path.join(outDir, `${sc.name}.py`), js = path.join(outDir, `${sc.name}.json`);
  fs.writeFileSync(py, `${PRELUDE}\n${HERO}\n`); fs.writeFileSync(js, JSON.stringify(j)); return { py: path.resolve(py), js: path.resolve(js), parts, res };
}
export function render(sc, outDir) {
  const { py, js, parts, res } = write(sc, outDir);
  const t = Date.now(), r = spawnSync(BLENDER, ['-b', '--factory-startup', '--python-exit-code', '3', '-P', py, '--', js], { encoding: 'utf8', maxBuffer: 1 << 28 });
  fs.writeFileSync(path.join(outDir, `${sc.name}.log`), `${r.stdout}\n---\n${r.stderr}`);
  if (r.status !== 0 || !r.stdout.includes('FORGE-OK')) { console.error(r.stdout.split('\n').slice(-25).join('\n'), r.stderr.split('\n').slice(-15).join('\n')); throw new Error(`${sc.name} failed (${r.status})`); }
  const nf = parts.reduce((s, p) => s + (p.faces ? p.faces.length : 0), 0); console.log(`${sc.name}: ${parts.length} parts, ${(nf / 1000).toFixed(0)}k faces, ${res.join('x')}, ${((Date.now() - t) / 1000).toFixed(1)} s, json ${(fs.statSync(js).size / 1e6).toFixed(0)} MB`);
}

/** Renders several scenes in one Blender launch (its start costs as much as a small scene). A scene is written by `write`, the launch reads them in turn. */
export function renderAll(list) {
  if (!list.length) return; const files = list.map(({ sc, dir }) => { const f = write(sc, dir); return { ...f, name: sc.name, dir }; }), first = files[0].dir, py = path.join(first, 'batch.py');
  fs.writeFileSync(py, 'import sys, json\nfor py, js in json.loads(' + JSON.stringify(JSON.stringify(files.map(f => [f.py, f.js]))) + '):\n    sys.argv = ["blender", "--", js]\n    exec(compile(open(py, encoding="utf-8").read(), py, "exec"), {"__name__": "__main__"})\n    print("[forge] scene", js, flush=True)\n');
  if (process.env.FORGE_DRY) { console.log("dry", files.length, py); return; }
  const t = Date.now(), r = spawnSync(BLENDER, ['-b', '--factory-startup', '--python-exit-code', '3', '-P', py], { encoding: 'utf8', maxBuffer: 1 << 28 }), ok = (r.stdout || '').split('FORGE-OK').length - 1;
  fs.writeFileSync(path.join(first, 'batch.log'), `${r.stdout}\n---\n${r.stderr}`); console.log(`${ok} of ${files.length} scenes in ${((Date.now() - t) / 1000).toFixed(0)} s`); for (const f of files) fs.rmSync(f.js, { force: true });
  if (r.status !== 0 || ok !== files.length) { console.error((r.stdout || '').split('\n').slice(-25).join('\n'), (r.stderr || '').split('\n').slice(-15).join('\n')); throw new Error(`batch failed (${r.status})`); }
}
/** A sculpted body with exact creases: `field(x, y)` is the distance to the border (positive inside); each zone
 * { to, h(x, y, d), mat } runs from the level of the zone before it (0 at the border) to `to`, clipped on the level set itself,
 * with its own vertices, so a chamfer's inner edge is a clean line and its normals never smear over it. The border falls to
 * `floor` in slot `wall`. */
export function zoned(bounds, step, floor, field, zones, wall) {
  const [x0, y0, x1, y1] = bounds, nx = Math.ceil((x1 - x0) / step), ny = Math.ceil((y1 - y0) / step), N = (nx + 1) * (ny + 1);
  const d = new Float32Array(N), id = (i, j) => j * (nx + 1) + i;
  for (let j = 0; j <= ny; j++) for (let i = 0; i <= nx; i++) d[id(i, j)] = field(x0 + i * step, y0 + j * step);
  const verts = [], faces = [], mats = [], C = [[0, 0], [1, 0], [1, 1], [0, 1]], walls = new Map(); let lo = 0;
  zones.forEach((zn, zi) => {
    const hi = zn.to, idx = new Map();
    const vert = (key, x, y, dv) => { let v = idx.get(key); if (v === undefined) { verts.push([x, y, zn.h(x, y, dv)]); v = verts.length - 1; idx.set(key, v); } return v; };
    for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) {
      const c = C.map(([a, b]) => id(i + a, j + b)), dv = c.map(k => d[k]); if (dv.every(v => v <= lo) || dv.every(v => v >= hi)) continue;
      const poly = [];
      for (let k = 0; k < 4; k++) {
        const p = k, q = (k + 1) % 4, dp = dv[p], dq = dv[q], P = [x0 + (i + C[p][0]) * step, y0 + (j + C[p][1]) * step], Q = [x0 + (i + C[q][0]) * step, y0 + (j + C[q][1]) * step];
        if (dp > lo && dp < hi) poly.push([vert(c[p], ...P, dp), false]);
        const cut = []; for (const L of [lo, hi]) if ((dp > L) !== (dq > L) && Number.isFinite(L)) cut.push([(L - dp) / (dq - dp), L]); cut.sort((a, b) => a[0] - b[0]);
        for (const [t, L] of cut) { const a = Math.min(c[p], c[q]), b = Math.max(c[p], c[q]), key = `${a}/${b}/${L === lo ? 'l' : 'h'}`; poly.push([vert(key, P[0] + (Q[0] - P[0]) * t, P[1] + (Q[1] - P[1]) * t, L), zi === 0 && L === lo]); }
      }
      if (poly.length < 3) continue;
      if (zi === 0) for (let k = 0; k < poly.length; k++) { const a = poly[k], b = poly[(k + 1) % poly.length]; if (a[1] && b[1]) {
        const down = v => { let w = walls.get(v); if (!w) { const [x, y, z] = verts[v]; verts.push([x, y, z], [x, y, floor]); w = [verts.length - 2, verts.length - 1]; walls.set(v, w); } return w; };
        const [ta, wa] = down(a[0]), [tb, wb] = down(b[0]); faces.push([ta, tb, wb, wa]); mats.push(wall); } }
      faces.push(poly.slice().reverse().map(v => v[0])); mats.push(zn.mat);
    }
    lo = hi;
  });
  return { verts, faces, mats, smooth: true };
}
/** The usual machined edge: a polished chamfer `c` px wide at `slope` (rise over run; 0.55 is 29 degrees and faces the softboxes), then the flat. */
export const chamfered = (top, c, slope = 0.55, flat = 0, edge = 1) => [{ to: c, h: (x, y, d) => top - (c - d) * slope, mat: edge }, { to: Infinity, h: () => top, mat: flat }];
/** Signed distance (positive inside) to a closed polygon. */
export function polyField(P) {
  return (x, y) => { let dm = Infinity, ins = false; for (let i = 0, j = P.length - 1; i < P.length; j = i++) { const [ax, ay] = P[j], [bx, by] = P[i], ex = bx - ax, ey = by - ay, wx = x - ax, wy = y - ay, t = clamp((wx * ex + wy * ey) / (ex * ex + ey * ey), 0, 1), dx = wx - ex * t, dy = wy - ey * t; dm = Math.min(dm, dx * dx + dy * dy); if ((ay > y) !== (by > y) && x < (bx - ax) * (y - ay) / (by - ay) + ax) ins = !ins; } return ins ? Math.sqrt(dm) : -Math.sqrt(dm); };
}

/** A machined edge with a crowned land: the polished chamfer, then a top that keeps curving gently (k px over w px), so a softbox slides over it instead of filling it. */
export const crowned = (top, c, k, w, slope = 0.55, flat = 0, edge = 1) => [{ to: c, h: (x, y, d) => top - (c - d) * slope, mat: edge }, { to: Infinity, h: (x, y, d) => { const u = Math.max(0, 1 - (d - c) / w); return top + k * (1 - u * u); }, mat: flat }];
