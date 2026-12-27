// Mesh helpers for the hero script's "mesh" parts: `cast` is the port of the film dash's function of the same name
// (git show ec65a6fa:tools/asset-forge/src/recipes/bugatti_tourbillon.rs), plus tubes and in-plane lathes.
const PX = 0.01, q = (v) => +v.toFixed(5);
export class Mesh { constructor() { this.v = []; this.f = []; this.m = []; }
  vert(x, y, z) { this.v.push([q(x * PX), q(-y * PX), q(z * PX)]); return this.v.length - 1; }
  face(idx, m = 0) { this.f.push(idx); this.m.push(m); }
  part(name, mats, smooth = true) { return { type: 'mesh', name, loc: [0, 0, 0], rot: 0, mats, verts: this.v, faces: this.f, fmats: this.m, smooth }; } }
export function cast([x0, y0, x1, y1], step, floor, field, height, slot, wallMat = 2) {
  const nx = Math.ceil((x1 - x0) / step), ny = Math.ceil((y1 - y0) / step), W = nx + 1, M = new Mesh();
  const d = new Float32Array(W * (ny + 1)); for (let j = 0; j <= ny; j++) for (let i = 0; i < W; i++) d[j * W + i] = field(x0 + i * step, y0 + j * step);
  const index = new Map(), walls = new Map(), key = (a, b) => (a < b ? a * 4e7 + b : b * 4e7 + a), pos = (id) => [x0 + (id % W) * step, y0 + Math.floor(id / W) * step], raw = [];
  const add = (x, y, z) => { raw.push([x, y, z]); return M.vert(x, y, z); };
  for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) {
    const c = [j * W + i, j * W + i + 1, (j + 1) * W + i + 1, (j + 1) * W + i];
    if (d[c[0]] <= 0 && d[c[1]] <= 0 && d[c[2]] <= 0 && d[c[3]] <= 0) continue;
    const poly = [];
    for (let k = 0; k < 4; k++) {
      const p = c[k], r = c[(k + 1) % 4], dp = d[p], dr = d[r];
      if (dp > 0) { let v = index.get(p * 4e7 + p); if (v === undefined) { const [x, y] = pos(p); v = add(x, y, height(x, y, dp)); index.set(p * 4e7 + p, v); } poly.push([v, false]); }
      if ((dp > 0) !== (dr > 0)) { const kk = key(p, r); let v = index.get(kk); if (v === undefined) { const a = pos(p), b = pos(r), t = Math.min(1, Math.max(0, dp / (dp - dr))); const x = a[0] + (b[0] - a[0]) * t, y = a[1] + (b[1] - a[1]) * t; v = add(x, y, height(x, y, 0)); index.set(kk, v); } poly.push([v, true]); }
    }
    if (poly.length < 3) continue;
    const mx = x0 + (i + 0.5) * step, my = y0 + (j + 0.5) * step, m = slot(mx, my, Math.max(0, field(mx, my)));
    if (floor !== null) for (let k = 0; k < poly.length; k++) { const a = poly[k], b = poly[(k + 1) % poly.length]; if (a[1] && b[1]) {
      const down = (v) => { let w = walls.get(v); if (!w) { const [x, y, z] = raw[v]; w = [add(x, y, z), add(x, y, floor)]; walls.set(v, w); } return w; };
      const [ta, wa] = down(a[0]), [tb, wb] = down(b[0]); M.face([ta, tb, wb, wa], wallMat); } }
    M.face(poly.map((p) => p[0]).reverse(), m);
  }
  return M;
}
// a tube (solid wall, or a rod when rIn = 0) swept along stations [x, y, tx, ty] at height z
export function sweep(st, z, rOut, rIn, sides = 28) {
  const M = new Mesh(), n = st.length, ring = (r) => st.map(([x, y, tx, ty]) => Array.from({ length: sides }, (_, k) => { const a = 2 * Math.PI * k / sides, c = Math.cos(a) * r; return M.vert(x - ty * c, y + tx * c, z + Math.sin(a) * r); }));
  const O = ring(rOut), I = rIn > 0 ? ring(rIn) : null;
  for (let i = 0; i < n - 1; i++) for (let k = 0; k < sides; k++) { const l = (k + 1) % sides; M.face([O[i][k], O[i][l], O[i + 1][l], O[i + 1][k]]); if (I) M.face([I[i][k], I[i + 1][k], I[i + 1][l], I[i][l]]); }
  for (const i of [0, n - 1]) { if (I) for (let k = 0; k < sides; k++) { const l = (k + 1) % sides; M.face([O[i][k], O[i][l], I[i][l], I[i][k]]); } else M.face(O[i].slice()); }
  return M;
}
// a turned part whose axis lies in the plane: from (x, y) along (dx, dy), profile [[s, r], ...]
export function turned(x, y, z, dx, dy, prof, sides = 32, M = new Mesh(), m = 0) {
  const rings = prof.map(([s, r]) => r < 0.01 ? [M.vert(x + dx * s, y + dy * s, z)] : Array.from({ length: sides }, (_, k) => { const a = 2 * Math.PI * (k + 0.5) / sides, c = Math.cos(a) * r; return M.vert(x + dx * s - dy * c, y + dy * s + dx * c, z + Math.sin(a) * r); }));
  for (let i = 0; i < rings.length - 1; i++) { const A = rings[i], B = rings[i + 1]; for (let k = 0; k < sides; k++) { const l = (k + 1) % sides; if (A.length === 1 && B.length === 1) continue; if (A.length === 1) M.face([A[0], B[k], B[l]], m); else if (B.length === 1) M.face([A[k], A[l], B[0]], m); else M.face([A[k], A[l], B[l], B[k]], m); } }
  return M;
}
