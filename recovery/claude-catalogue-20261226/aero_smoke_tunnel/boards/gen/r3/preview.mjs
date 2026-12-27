// CPU check of a Blender job before it takes a graphics slot: a z-buffer view from above with one light, so holes, flipped faces and
// misplaced parts show. usage: node preview.mjs <job.json> <out.png> [x y w h scale]   (local px)
import { readFileSync } from 'node:fs';
import { savePng } from './png.mjs';
const [src, out, ...r] = process.argv.slice(2), j = JSON.parse(readFileSync(src, 'utf8')), K = 100;
const [ox, oy] = [j.frame.centre[0] * K, -j.frame.centre[1] * K], full = j.frame.ortho_scale * K, asp = j.frame.res[1] / j.frame.res[0];
const [X, Y, WW, HH, S] = r.length ? r.map(Number) : [ox - full / 2, oy - full * asp / 2, full, full * asp, 1];
const W = Math.round(WW * S), H = Math.round(HH * S), zb = new Float32Array(W * H).fill(-1e9), o = new Float32Array(W * H * 3);
const mats = Object.fromEntries(j.materials.map((m) => [m.name, m])); let flipped = 0, tris = 0;
const L = [-0.45, -0.45, 0.77];
function tri(a, b, c, m) { // points in local px, y down, z up
  const ax = (a[0] - X) * S, ay = (a[1] - Y) * S, bx = (b[0] - X) * S, by = (b[1] - Y) * S, cx = (c[0] - X) * S, cy = (c[1] - Y) * S;
  const ux = b[0] - a[0], uy = b[1] - a[1], uz = b[2] - a[2], vx = c[0] - a[0], vy = c[1] - a[1], vz = c[2] - a[2];
  let nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx; const l = Math.hypot(nx, ny, nz) || 1; nx /= l; ny /= l; nz /= l; tris++;
  const up = nz < 0 ? -1 : 1; const area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax); if (Math.abs(area) < 1e-9) return;
  const d = Math.max(0, up * (nx * L[0] + ny * L[1] + nz * L[2])), lit = 0.10 + 0.9 * d; const x0 = Math.max(0, Math.floor(Math.min(ax, bx, cx))), x1 = Math.min(W - 1, Math.ceil(Math.max(ax, bx, cx))), y0 = Math.max(0, Math.floor(Math.min(ay, by, cy))), y1 = Math.min(H - 1, Math.ceil(Math.max(ay, by, cy)));
  const mt = mats[m], col = mt?.kind === 'glass' ? null : (mt?.color ?? [1, 0, 1]);
  if (!col) return;
  for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) { const px = x + 0.5, py = y + 0.5; const w0 = ((bx - px) * (cy - py) - (by - py) * (cx - px)) / area, w1 = ((cx - px) * (ay - py) - (cy - py) * (ax - px)) / area, w2 = 1 - w0 - w1; if (w0 < -1e-6 || w1 < -1e-6 || w2 < -1e-6) continue; const z = w0 * a[2] + w1 * b[2] + w2 * c[2], i = y * W + x; if (z <= zb[i]) continue; zb[i] = z; for (let k = 0; k < 3; k++) o[i * 3 + k] = Math.max(0.004, Math.min(1, (0.03 + 0.55 * col[k]) * lit)); }
}
for (const p of j.parts) {
  const mt = p.mats, lz = (p.loc?.[2] ?? 0) * K, lx = (p.loc?.[0] ?? 0) * K, ly = -(p.loc?.[1] ?? 0) * K;
  if (p.verts) { const v = p.verts.map((q) => [q[0] * K + lx, -q[1] * K + ly, q[2] * K + lz]); for (const [i, f] of p.faces.entries()) for (let k = 1; k + 1 < f.length; k++) tri(v[f[0]], v[f[k]], v[f[k + 1]], mt[p.face_mats?.[i] ?? p.fmats?.[i] ?? 0]); }
  else if (p.type === 'lathe') { const n = Math.min(p.segs, 96); for (let s = 0; s < n; s++) { const a = (s / n) * 2 * Math.PI, b = ((s + 1) / n) * 2 * Math.PI, P = (q, t) => [lx + q[0] * K * Math.cos(t), ly + q[0] * K * Math.sin(t), lz + q[1] * K]; for (let k = 0; k + 1 < p.profile.length; k++) { const u = p.profile[k], w = p.profile[k + 1], m = mt[u[2] ?? 0]; tri(P(u, a), P(w, a), P(w, b), m); tri(P(u, a), P(w, b), P(u, b), m); } } }
  else if (p.type === 'extrude') { const c = p.outline.map((q) => [q[0] * K + lx, -q[1] * K + ly, lz]); for (let k = 1; k + 1 < c.length; k++) tri(c[0], c[k], c[k + 1], mt[0]); }
}
savePng(out, W, H, o); console.log(out, W, 'x', H, tris, 'triangles', j.parts.length, 'parts');
