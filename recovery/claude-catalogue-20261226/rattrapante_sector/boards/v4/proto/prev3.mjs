// A CPU look-dev preview of the plate: rasterises the parts straight down, then shades every pixel with GGX samples against the rig's
// area lights and a height-map march for occlusion. No bounces beyond one dimmed second look, so it is for choosing lights and shapes, not a deliverable.
// node prev.mjs <out.png> '<json opts>' : opts = { view, plate, rig, rigs, gain, spp, ss, crop:[x,y,w,h] local px, zoom, knee, cap, az, ...all.mjs opts }
import * as L from './lib.mjs'; import * as G from './geo3.mjs'; import { writePNG } from './png.mjs'; import { depth, ply, lum } from './ply.mjs'; import { scene } from './all3.mjs';
const { rad } = L;
export function tris(parts) { // flattened: positions, normals, part-local xy for the finish, material
  const T = []; const mats = [];
  for (const p of parts) {
    const c = Math.cos(rad(p.rot || 0)), s = Math.sin(rad(p.rot || 0)), base = mats.length; mats.push(...p.mats);
    let V, F, FM, smooth;
    if (p.type === 'mesh') { ({ verts: V, faces: F, mats: FM, smooth } = p.m); }
    else if (p.type === 'lathe') { const seg = 96, pr = p.profile; V = []; F = []; FM = []; smooth = true; const ci = [], co = []; const cols = [];
      pr.forEach((q, i) => { cols.push(q); ci.push(cols.length - 1); if (q[3] && i > 0 && i + 1 < pr.length) cols.push(q); co.push(cols.length - 1); });
      for (let k = 0; k < seg; k++) for (const q of cols) V.push([q[0] * Math.sin(k / seg * 2 * Math.PI), -q[0] * Math.cos(k / seg * 2 * Math.PI), q[1]]);
      for (let k = 0; k < seg; k++) for (let i = 0; i + 1 < pr.length; i++) { const a = k * cols.length, b = ((k + 1) % seg) * cols.length; F.push([a + co[i], b + co[i], b + ci[i + 1], a + ci[i + 1]]); FM.push(pr[i][2]); } }
    else { V = p.outline.map(([x, y]) => [x, y, p.thick]); F = [V.map((_, i) => i)]; FM = [0]; smooth = false; }
    const W = V.map(([x, y, z]) => [x * c - y * s + p.at[0], x * s + y * c + p.at[1], z + p.z]), N = smooth ? V.map(() => [0, 0, 0]) : null, fn = [];
    for (const f of F) { let nx = 0, ny = 0, nz = 0; for (let i = 0; i < f.length; i++) { const a = W[f[i]], b = W[f[(i + 1) % f.length]]; nx += (a[1] - b[1]) * (a[2] + b[2]); ny += (a[2] - b[2]) * (a[0] + b[0]); nz += (a[0] - b[0]) * (a[1] + b[1]); } if (nz < 0) { nx = -nx; ny = -ny; nz = -nz; } fn.push([nx, ny, nz]); if (smooth) for (const i of f) { N[i][0] += nx; N[i][1] += ny; N[i][2] += nz; } }
    F.forEach((f, k) => { for (let i = 1; i + 1 < f.length; i++) T.push([W[f[0]], W[f[i]], W[f[i + 1]], smooth ? N[f[0]] : fn[k], smooth ? N[f[i]] : fn[k], smooth ? N[f[i + 1]] : fn[k], base + FM[k], p.at, c, s]); });
  }
  return { T, mats };
}
export function raster({ T, mats }, box, S) {
  const [bx, by, bw, bh] = box, W = Math.round(bw * S), H = Math.round(bh * S), Z = new Float32Array(W * H).fill(-1e9), N = new Float32Array(W * H * 3), M = new Int16Array(W * H).fill(-1), P = new Float32Array(W * H * 2);
  for (const [a, b, c, na, nb, nc, m, at, co, si] of T) {
    const ax = (a[0] - bx) * S, ay = (a[1] - by) * S, qx = (b[0] - bx) * S, qy = (b[1] - by) * S, cx = (c[0] - bx) * S, cy = (c[1] - by) * S, ar = (qx - ax) * (cy - ay) - (cx - ax) * (qy - ay); if (Math.abs(ar) < 1e-9) continue;
    const x0 = Math.max(0, Math.ceil(Math.min(ax, qx, cx) - .5)), x1 = Math.min(W - 1, Math.floor(Math.max(ax, qx, cx) - .5)), y0 = Math.max(0, Math.ceil(Math.min(ay, qy, cy) - .5)), y1 = Math.min(H - 1, Math.floor(Math.max(ay, qy, cy) - .5));
    for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) { const X = x + .5, Y = y + .5, w0 = ((qx - X) * (cy - Y) - (cx - X) * (qy - Y)) / ar, w1 = ((cx - X) * (ay - Y) - (ax - X) * (cy - Y)) / ar, w2 = 1 - w0 - w1; if (w0 < -1e-5 || w1 < -1e-5 || w2 < -1e-5) continue;
      const z = w0 * a[2] + w1 * b[2] + w2 * c[2], i = y * W + x; if (z <= Z[i]) continue; Z[i] = z; M[i] = m; let nx = w0 * na[0] + w1 * nb[0] + w2 * nc[0], ny = w0 * na[1] + w1 * nb[1] + w2 * nc[1], nz = w0 * na[2] + w1 * nb[2] + w2 * nc[2]; const l = Math.hypot(nx, ny, nz) || 1; N[i * 3] = nx / l; N[i * 3 + 1] = ny / l; N[i * 3 + 2] = nz / l;
      const lx = bx + X / S - at[0], ly = by + Y / S - at[1]; P[i * 2] = lx * co + ly * si; P[i * 2 + 1] = -lx * si + ly * co; }
  }
  return { W, H, Z, N, M, P, mats, box, S };
}
const frac = x => x - Math.floor(x);
/** Lights of a rig as rectangles: centre, two half axes, normal, radiance. y down, z up, in px. */
function rects(o, span, target) {
  const spec = o.lights || L.RIGS[o.rig ?? 'window'], az0 = o.az ?? -135; return spec.map(q => Array.isArray(q[1]) ? L.panel(q, az0) : q).map(([name, da, el, dist, w, h, power, color, strip]) => { const a = rad(az0 + da), e = rad(el), d = dist * span, dir = [Math.cos(a) * Math.cos(e), Math.sin(a) * Math.cos(e), Math.sin(e)], c = [target[0] + dir[0] * d, target[1] + dir[1] * d, dir[2] * d];
    // Blender's track-to: local x lies level, local y points up the sky
    const ux = [-dir[1], dir[0], 0], ul = Math.hypot(ux[0], ux[1]) || 1; ux[0] /= ul; ux[1] /= ul; const uy = [ux[1] * dir[2] - 0 * dir[1], 0 * dir[0] - ux[0] * dir[2], ux[0] * dir[1] - ux[1] * dir[0]]; const p = power * ((o.gain || {})[name] ?? 1);
    return { name, c, n: dir, ux, uy, hx: w * span / 2, hy: h * span / 2, L: color.map(q => q * p * 10 * dist * dist / (Math.PI * w * h) * 1.02) }; });
}
export function shade(R, o) {
  const { W, H, Z, N, M, P, mats, box, S } = R, out = new Float32Array(W * H * 4), Ls = rects(o, o.span, o.target || [0, -40]), spp = o.spp || 48, env = (o.hdri ?? 0.05) * 0.55, ex = 2 ** (o.exposure ?? -3), n2 = Math.ceil(Math.sqrt(spp));
  const hit = (px, py, pz, dx, dy, dz, r) => { // what a ray sees: a light, the sky, or a neighbour (dark)
    for (let k = 1; k <= 9; k++) { const t = 1.1 * 1.62 ** k, hz = pz + dz * t; if (hz > 40) break; const X = Math.floor((px + dx * t - box[0]) * S), Y = Math.floor((py + dy * t - box[1]) * S); if (X < 0 || Y < 0 || X >= W || Y >= H) break; if (Z[Y * W + X] > hz + 0.15) { r[0] = r[1] = r[2] = 0.012; return; } }
    r[0] = r[1] = r[2] = env; for (const q of Ls) { const dn = dx * q.n[0] + dy * q.n[1] + dz * q.n[2]; if (dn <= 0) continue; const t = ((q.c[0] - px) * q.n[0] + (q.c[1] - py) * q.n[1] + (q.c[2] - pz) * q.n[2]) / dn, hx = px + dx * t - q.c[0], hy = py + dy * t - q.c[1], hz = pz + dz * t - q.c[2]; if (Math.abs(hx * q.ux[0] + hy * q.ux[1] + hz * q.ux[2]) < q.hx && Math.abs(hx * q.uy[0] + hy * q.uy[1] + hz * q.uy[2]) < q.hy) { r[0] += q.L[0]; r[1] += q.L[1]; r[2] += q.L[2]; } } };
  const rr = [0, 0, 0]; let seed = 1; const rnd = () => { seed = Math.imul(seed ^ (seed >>> 15), 2246822519) + 0x9E3779B9 | 0; seed ^= seed >>> 13; return (seed >>> 0) / 4294967296; };
  for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) { const id = j * W + i, m = M[id]; if (m < 0) continue; const d = mats[m], X = box[0] + (i + .5) / S, Y = box[1] + (j + .5) / S, z = Z[id] + 0.05, lx = P[id * 2], ly = P[id * 2 + 1]; let nx = N[id * 3], ny = N[id * 3 + 1], nz = N[id * 3 + 2]; const o4 = id * 4; out[o4 + 3] = 1;
    if (d.kind === 'emission') { continue; } seed = (id * 2654435761 | 0) ^ 0x5bd1e995;
    let col = d.color, rough = d.rough, an = d.aniso || 0, tx = 1, ty = 0, metal = d.kind === 'metal' ? 1 : 0, coat = d.coat || 0;
    const rad0 = Math.hypot(lx, ly) || 1; let g = 0, across = [0, 0];
    if (d.finish === 'spun') { tx = -ly / rad0; ty = lx / rad0; across = [lx / rad0, ly / rad0]; g = gn(rad0 / 2, 7) * .6 + gn(rad0 / 16, 9) * .4; } else if (d.finish === 'sunray') { tx = lx / rad0; ty = ly / rad0; g = gn(Math.atan2(ly, lx) * 200 / 2, 3) * .6 + gn(Math.atan2(ly, lx) * 12, 5) * .4; } else if (d.finish === 'linear') { g = gn(ly / 2, 11) * .6 + gn(ly / 16, 13) * .4; }
    if (d.pv) { const wx = lx + d.pv.at[0], wy = ly + d.pv.at[1], q = ply(o.v, wx, wy), lu = lum(o.v, wx, wy); tx = Math.cos(q.a); ty = Math.sin(q.a); const c = d.pv.lo + (d.pv.hi - d.pv.lo) * lu; col = (d.pv.tint || [1, 1, 1]).map(k => k * c); metal = 1; an = d.aniso; rough = d.rough * (1 - .45 * lu); }
    if (g) { col = col.map(q => q * (1 + .15 * g)); rough = Math.max(.03, rough + .1 * g * (d.finish ? 1 : 0)); }
    if (d.finish === 'bead') { rough += .06 * gn(lx / 1.1 + 57 * Math.floor(ly / 1.1), 17); }
    // tangent frame on the surface
    let td = tx * nx + ty * ny; let t0 = tx - nx * td, t1 = ty - ny * td, t2 = -nz * td; const tl = Math.hypot(t0, t1, t2) || 1; t0 /= tl; t1 /= tl; t2 /= tl; const b0 = ny * t2 - nz * t1, b1 = nz * t0 - nx * t2, b2 = nx * t1 - ny * t0;
    // Blender: tangent along the grain; alpha is wide across it
    const asp = Math.sqrt(1 - .9 * an), a2 = rough * rough, ax = a2 * asp, ay = a2 / asp; let r = 0, gg = 0, b = 0;
    const spec = (axx, ayy, F0, wgt) => { const vx = t2, vy = b2, vz = nz; for (let k = 0; k < spp; k++) { const u1 = (k + rnd()) / spp, u2 = rnd();
        // Heitz 2018 VNDF
        let hx = axx * vx, hy = ayy * vy, hz = vz; let l = Math.hypot(hx, hy, hz); hx /= l; hy /= l; hz /= l; const ls = hx * hx + hy * hy; let e0, e1, e2; if (ls > 1e-9) { const q = 1 / Math.sqrt(ls); e0 = -hy * q; e1 = hx * q; e2 = 0; } else { e0 = 1; e1 = 0; e2 = 0; } const f0 = hy * e2 - hz * e1, f1 = hz * e0 - hx * e2, f2 = hx * e1 - hy * e0, rp = Math.sqrt(u1), ph = 2 * Math.PI * u2, p1 = rp * Math.cos(ph); let p2 = rp * Math.sin(ph); const s = .5 * (1 + hz); p2 = (1 - s) * Math.sqrt(1 - p1 * p1) + s * p2; const p3 = Math.sqrt(Math.max(0, 1 - p1 * p1 - p2 * p2)); let mx = p1 * e0 + p2 * f0 + p3 * hx, my = p1 * e1 + p2 * f1 + p3 * hy, mz = p1 * e2 + p2 * f2 + p3 * hz; mx *= axx; my *= ayy; mz = Math.max(1e-6, mz); l = Math.hypot(mx, my, mz); mx /= l; my /= l; mz /= l;
        const vh = vx * mx + vy * my + vz * mz, ox = 2 * vh * mx - vx, oy = 2 * vh * my - vy, oz = 2 * vh * mz - vz; if (oz <= 0) continue; const lam = (Math.sqrt(1 + (axx * axx * ox * ox + ayy * ayy * oy * oy) / (oz * oz)) - 1) / 2, G1 = 1 / (1 + lam), fr = (1 - vh) ** 5; const dx = ox * t0 + oy * b0 + oz * nx, dy = ox * t1 + oy * b1 + oz * ny, dz = ox * t2 + oy * b2 + oz * nz; hit(X, Y, z, dx, dy, dz, rr); const q = G1 * wgt / spp; r += q * rr[0] * (F0[0] + (1 - F0[0]) * fr); gg += q * rr[1] * (F0[1] + (1 - F0[1]) * fr); b += q * rr[2] * (F0[2] + (1 - F0[2]) * fr); } };
    if (metal) spec(ax, ay, col, 1); else { const f = d.spec !== undefined && d.kind === 'dielectric' ? .08 * d.spec : .04; spec(a2, a2, [f, f, f], 1); if (coat) { const cr = (d.coat_rough ?? .04) ** 2 + 1e-4; spec(cr, cr, [.04, .04, .04], coat); }
      let dr = 0, dg = 0, db = 0, nd = Math.max(8, spp >> 1); for (let k = 0; k < nd; k++) { const u = (k + rnd()) / nd, p = 2 * Math.PI * rnd(), q = Math.sqrt(u), cx = q * Math.cos(p), cy = q * Math.sin(p), cz = Math.sqrt(1 - u); hit(X, Y, z, cx * t0 + cy * b0 + cz * nx, cx * t1 + cy * b1 + cz * ny, cx * t2 + cy * b2 + cz * nz, rr); dr += rr[0]; dg += rr[1]; db += rr[2]; } r += dr / nd * col[0]; gg += dg / nd * col[1]; b += db / nd * col[2]; if (d.kind === 'jewel') { r += .55 * d.emit_strength * d.emit[0]; } }
    out[o4] = r * ex; out[o4 + 1] = gg * ex; out[o4 + 2] = b * ex; }
  return { W, H, px: out };
}
const gh = (i, s) => { let h = Math.imul(i, 374761393) ^ Math.imul(s, 668265263); h = Math.imul(h ^ (h >>> 13), 1274126177); return ((h ^ (h >>> 16)) >>> 0) / 2147483648 - 1; };
function gn(x, s) { const i = Math.floor(x), f = x - i, u = f * f * (3 - 2 * f); return gh(i, s) * (1 - u) + gh(i + 1, s) * u; }
export function finish(im, ss, knee, cap, gain, zoom) { // box down, roll off, encode, zoom by whole px
  const w = Math.floor(im.W / ss), h = Math.floor(im.H / ss), z = zoom || 1, W = w * z, H = h * z, px = new Float32Array(W * H * 4), ys = [], enc = v => v <= .0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - .055;
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { let c = [0, 0, 0]; for (let b = 0; b < ss; b++) for (let a = 0; a < ss; a++) { const i = ((y * ss + b) * im.W + x * ss + a) * 4; for (let k = 0; k < 3; k++) c[k] += im.px[i + k] * gain / (ss * ss); } const Y = .2126 * c[0] + .7152 * c[1] + .0722 * c[2]; if (Y > knee) { const t = (knee + (cap - knee) * (1 - Math.exp(-(Y - knee) / (cap - knee)))) / Y; c = c.map(q => q * t); } const Y2 = .2126 * c[0] + .7152 * c[1] + .0722 * c[2]; if (Y2 > .002) ys.push(Y2);
    for (let b = 0; b < z; b++) for (let a = 0; a < z; a++) { const i = ((y * z + b) * W + x * z + a) * 4; for (let k = 0; k < 3; k++) px[i + k] = enc(Math.min(1, c[k])); px[i + 3] = 1; } }
  ys.sort((a, b) => a - b); const q = f => (ys[Math.floor((ys.length - 1) * f)] || 0).toFixed(3); return { W, H, px, stat: `lit ${ys.length}: p50 ${q(.5)} p90 ${q(.9)} p95 ${q(.95)} p99 ${q(.99)} max ${q(1)}` };
}
if (process.argv[1].endsWith('prev3.mjs')) {
  const out = process.argv[2], o = JSON.parse(process.argv[3] || '{}'), v = G.V[o.view || 'cockpit'], t0 = Date.now(), parts = scene(o), box = o.crop || v.env, ss = o.ss || 2, R = raster(tris(parts), box, ss), t1 = Date.now(), im = shade(R, { ...o, v, span: v.env[2] }), f = finish(im, ss, o.knee ?? .12, o.cap ?? .35, o.gain2 ?? 1, o.zoom || 1); writePNG(out, f, true); console.log(out.split('/').pop(), f.W + 'x' + f.H, f.stat, `${t1 - t0} + ${Date.now() - t1} ms`);
}
