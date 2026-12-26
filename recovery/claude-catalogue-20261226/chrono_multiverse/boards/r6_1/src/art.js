// Composes the r6.1 board art (everything but the text) for one state, in linear light, as a crop. Scratch tool.
// node art.js <state> <out dir>
'use strict';
const fs = require('fs'), path = require('path'), png = require('./png.js');
const { trace, VIEWS, xrpm, SHIFT, PRIMARY } = require('./trace2.js');
const REPO = 'C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-chrono-multiverse-ef8f46/';
const hex = (h) => [1, 3, 5].map((i) => png.dec(parseInt(h.slice(i, i + 2), 16) / 255));
const LIM = 8700, SH = 0.97 * LIM, ST1 = 0.75 * SH;
const X = (v, r) => xrpm(VIEWS[v], r);
const full = (v) => ({ x0: VIEWS[v].l, x1: VIEWS[v].r });
const STATES = {
  '01_idle': { view: 'cockpit', sg: 0.8, clamp: 0.5, look: { k: 9 }, rpm: 850, h: 44, drops: [0, 0, 0, 0], dh: 0 },
  '02_mid_cruise': { view: 'cockpit', sg: 0.82, clamp: 0.5, rpm: 5200, h: 86, lean: 10, drops: [1, 1, 2, 1], dh: 34 },
  '03_build_up': { view: 'cockpit', sg: 0.82, clamp: 0.5, rpm: 7600, h: 98, seam: { x0: X('cockpit', ST1), x1: X('cockpit', 7600), level: 0.62, col: 'primary', under: 0.30 }, drops: [0, 0, 2, 2], dh: 36 },
  '04_shift': { view: 'cockpit', sg: 1.2, rpm: 8500, h: 100, seam: { ...full('cockpit'), level: 1, col: 'shift', under: 1 }, drops: [0, 0, 3, 3], dh: 40, cue: 1 },
  '05_limiter_on': { view: 'cockpit', sg: 1.1, rpm: 8700, h: 100, limit: true, seam: { ...full('cockpit'), level: 0.6, col: 'shift', under: 1 }, drops: [0, 0, 2, 2], dh: 38, cue: 0.6, tip: 1 },
  '06_limiter_off': { view: 'cockpit', sg: 1.1, rpm: 8700, h: 100, limit: true, seam: { ...full('cockpit'), level: 0.6, col: 'shift', under: 1 }, drops: [0, 0, 2, 2], dh: 38, cue: 0.6, tip: 0 },
  '07_hood_cruise': { view: 'hood', sg: 0.82, clamp: 0.5, rpm: 5200, h: 86, lean: 10, drops: [1, 1, 2, 1], dh: 34 },
  '08_hood_shift': { view: 'hood', sg: 1.2, rpm: 8500, h: 100, seam: { ...full('hood'), level: 1, col: 'shift', under: 1 }, drops: [0, 0, 3, 3], dh: 40, cue: 1 },
  '09_hood_limiter_on': { view: 'hood', sg: 1.1, rpm: 8700, h: 100, limit: true, seam: { ...full('hood'), level: 0.6, col: 'shift', under: 1 }, drops: [0, 0, 2, 2], dh: 38, cue: 0.6, tip: 1 },
};
const CROP = { cockpit: { x: 1160, y: 1480, w: 1520, h: 640 }, hood: { x: 1000, y: 1500, w: 1840, h: 480 } };

class Canvas {
  constructor(r) { this.r = r; this.p = new Float32Array(r.w * r.h * 3); this.e = new Float32Array(r.w * r.h * 3); }
  px(x, y) { x -= this.r.x; y -= this.r.y; return x < 0 || y < 0 || x >= this.r.w || y >= this.r.h ? -1 : (y * this.r.w + x) * 3; }
  over(x, y, c, a) { const o = this.px(x, y); if (o < 0 || a <= 0) return; for (let i = 0; i < 3; i++) this.p[o + i] = c[i] * a + this.p[o + i] * (1 - a); }
  emit(x, y, c, k) { const o = this.px(x, y); if (o < 0) return; for (let i = 0; i < 3; i++) { this.p[o + i] = Math.min(1.4, this.p[o + i] + c[i] * k); this.e[o + i] += c[i] * k; } }
  layer(t, x0, y0, col, bloom = 1) { for (let y = 0; y < t.h; y++) for (let x = 0; x < t.w; x++) { const q = (y * t.w + x) * 5, o = this.px(x + x0, y + y0); if (o < 0) continue; const a = t.px[q + 3]; for (let i = 0; i < 3; i++) { this.p[o + i] = t.px[q + i] + this.p[o + i] * (1 - a); if (col) this.e[o + i] += t.px[q + 4] * col[i] * bloom; } } }
  seg(ax, ay, bx, by, w, c, k = 1, emit = false) {
    const m = w / 2 + 1, l2 = (bx - ax) ** 2 + (by - ay) ** 2 || 1;
    for (let y = Math.floor(Math.min(ay, by) - m); y <= Math.max(ay, by) + m; y++) for (let x = Math.floor(Math.min(ax, bx) - m); x <= Math.max(ax, bx) + m; x++) {
      const t = Math.min(1, Math.max(0, ((x + 0.5 - ax) * (bx - ax) + (y + 0.5 - ay) * (by - ay)) / l2)), d = Math.hypot(x + 0.5 - ax - t * (bx - ax), y + 0.5 - ay - t * (by - ay)), a = Math.min(1, Math.max(0, w / 2 + 0.5 - d)) * Math.min(1, w) * k;
      if (a > 0) { if (emit) this.emit(x, y, c, a); else this.over(x, y, c, a); }
    }
  }
  // sRGB straight-alpha PNG, scaled by `s` (area filter when smaller), light gain g, tint
  image(file, x0, y0, s = 1, g = 1, src = null, tint = null, top = 9) {
    const L = png.read(REPO + file), r = src || { x: 0, y: 0, w: L.w, h: L.h }, W = Math.round(r.w * s), H = Math.round(r.h * s), n = s < 1 ? Math.ceil(1 / s) + 1 : 1;
    for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
      let a = 0; const c = [0, 0, 0];
      for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) { const u = Math.min(L.w - 1, Math.floor(r.x + (x + (i + 0.5) / n) / s)), v = Math.min(L.h - 1, Math.floor(r.y + (y + (j + 0.5) / n) / s)), q = (v * L.w + u) * 4, k = L.px[q + 3]; a += k; for (let m = 0; m < 3; m++) c[m] += k * (tint ? tint[m] : Math.min(top, png.dec(L.px[q + m]) * g)); }
      if (a > 0) this.over(x0 + x, y0 + y, c.map((v) => v / a), a / (n * n));
    }
  }
  blur(sig) {
    const { w, h } = this.r, k = []; const R = Math.ceil(sig * 2.8); let S = 0; for (let i = -R; i <= R; i++) { const v = Math.exp(-(i * i) / (2 * sig * sig)); k.push(v); S += v; }
    const a = new Float32Array(this.e.length), b = new Float32Array(this.e.length);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const o = (y * w + x) * 3; for (let i = -R; i <= R; i++) { const u = x + i; if (u < 0 || u >= w) continue; const q = (y * w + u) * 3, m = k[i + R] / S; a[o] += this.e[q] * m; a[o + 1] += this.e[q + 1] * m; a[o + 2] += this.e[q + 2] * m; } }
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const o = (y * w + x) * 3; for (let i = -R; i <= R; i++) { const u = y + i; if (u < 0 || u >= h) continue; const q = (u * w + x) * 3, m = k[i + R] / S; b[o] += a[q] * m; b[o + 1] += a[q + 1] * m; b[o + 2] += a[q + 2] * m; } }
    return b;
  }
  bloom() { const a = this.blur(3.2), b = this.blur(11); for (let i = 0; i < this.p.length; i++) this.p[i] += a[i] * 0.55 + b[i] * 0.42; }
  save(f) { const n = this.r.w * this.r.h, b = Buffer.alloc(n * 3); for (let i = 0; i < n * 3; i++) b[i] = Math.round(png.enc(this.p[i]) * 255); fs.writeFileSync(f, png.write(this.r.w, this.r.h, 3, b)); }
}

const VER = 'c2', crypto = require('crypto');
async function cached(st, rect) {
  const { drops, dh, cue, tip, ...core } = st, f = 'cache_' + crypto.createHash('md5').update(VER + JSON.stringify([core, rect])).digest('hex').slice(0, 12) + '.f32';
  if (fs.existsSync(f)) { const b = fs.readFileSync(f); return { w: Math.round(rect.w), h: Math.round(rect.h), px: new Float32Array(b.buffer, b.byteOffset, b.length / 4) }; }
  const t = await trace(st, rect, 3, 1); fs.writeFileSync(f, Buffer.from(t.px.buffer)); return t;
}
const STEEL = hex('#5C5F64'), TICK = hex('#6C6F74'), RED = hex('#A51E28');
async function art(name, dir) {
  const st = { ...STATES[name], limiter: LIM }, v = VIEWS[st.view], A = v.arc, hood = st.view === 'hood', C = new Canvas(CROP[st.view]), dy = v.dr * Math.sin((v.el * Math.PI) / 180);
  const col = st.seam ? (st.seam.col === 'shift' ? SHIFT : PRIMARY) : null, yc = (x) => A.y(x);
  // cores under the rail ends: the Blender render, two windings shorter in the hood
  const cores = hood ? [v.l + 34, v.r - 34] : [1252, 2588];
  for (const cx of cores) { const y0 = Math.round(yc(cx) + dy + v.face - 3), f = 'assets/clusters/chrono_multiverse/core_0.png';
    if (!hood) C.image(f, Math.round(cx - 44), y0, 1, 0.35); else { C.image(f, Math.round(cx - 44), y0, 1, 0.35, { x: 0, y: 0, w: 88, h: 133 }); C.image(f, Math.round(cx - 44), y0 + 133, 1, 0.35, { x: 0, y: 209, w: 88, h: 71 }); } }
  // upright ticks on the rail's rear edge
  for (let k = 1; k < 18; k++) { const x = X(st.view, k * 500), t = A.th(x), y = yc(x) - dy, h = k % 2 ? 8 : 13; C.seg(x, y + 1, x + h * Math.sin(t), y - h * Math.cos(t), 1.6, STEEL); }
  const y0 = hood ? 1510 : 1500, rh = hood ? 210 : 235;
  const crown = await cached(st, { x: v.l - 6, y: y0, w: v.r - v.l + 12, h: rh });
  if (st.lean) { const x = X(st.view, st.rpm) + 16, b = yc(x) - dy - 2, t = b - (hood ? 90 : 96); for (let y = b; y > t; y -= 10) C.seg(x, y, x, y - 5, 1.4, STEEL); C.seg(x - 6, t, x + 6, t, 1.4, STEEL); }
  C.layer(crown, v.l - 6, y0, col);
  // scale marks in the front face, broken by the seam; red sector on the lip
  for (let k = 0; k <= 9; k++) { const x = X(st.view, k * 1000), t = A.th(x), e = yc(x) + dy, nx = -Math.sin(t), ny = Math.cos(t); for (const [a, b] of [[0.4, 3.6], [9.2, 12]]) C.seg(x + nx * a, e + ny * a, x + nx * b, e + ny * b, 1.8, TICK); }
  if (!st.cue) for (let x = X(st.view, SH); x < X(st.view, LIM); x += 6) { const x1 = Math.min(X(st.view, LIM), x + 6); C.seg(x, yc(x) + dy + 0.6, x1, yc(x1) + dy + 0.6, 2.4, RED); }
  // the tall spike's tip: the only thing that flashes
  if (st.tip) { const s = X(st.view, LIM), t = A.th(s), n = v.tall * Math.cos((v.el * Math.PI) / 180) - 1, tx = A.cx + (A.R + n) * Math.sin(t), ty = A.cy - (A.R + n) * Math.cos(t), ux = -Math.sin(t), uy = Math.cos(t), gx = tx + ux * 7, gy = ty + uy * 7;
    for (let y = Math.floor(gy - 21); y <= gy + 21; y++) for (let x = Math.floor(gx - 21); x <= gx + 21; x++) { const px = x + 0.5, py = y + 0.5, a = (px - tx) * ux + (py - ty) * uy, b = Math.abs(-(px - tx) * uy + (py - ty) * ux), r = Math.hypot(px - gx, py - gy); const o = C.px(x, y); if (o < 0) continue;
      const body = Math.max(0, Math.min(1, a * 0.36 + 1.3 - b)) * Math.max(0, 1 - Math.max(0, a - 5) / 13), glow = r < 20 ? 0.62 * (1 - r / 20) ** 2 : 0; for (let i = 0; i < 3; i++) C.p[o + i] = Math.min(1.3, C.p[o + i] * (1 - body) + body * 1.2 + glow * [1, 0.93, 0.86][i]); } }
  // pole piece and its micro-spike ring
  const py = hood ? 1886 : 1918, ps = 1; C.image('assets/clusters/chrono_multiverse/pole_0.png', 1760, py - 34, ps, 0.6, null, null, 0.3);
  if (st.cue) { let q = null; for (let i = 0; i <= 90; i++) { const a = (Math.PI * i) / 90, p = [1920 + 149 * Math.cos(a), py + 1 + 21.6 * Math.sin(a)]; if (q) C.seg(q[0], q[1], p[0], p[1], 2.2, SHIFT, st.cue, true); q = p; } }
  const ring = await trace({ view: 'ring', sg: st.cue ? 0.8 : 0.42, clamp: st.cue ? 1 : 0.3, h: 6 + 6 * Math.min(1, st.h / 90), seam: st.cue ? { x0: 1700, x1: 2140, level: st.cue, col: 'shift', under: 0.9 } : null }, { x: 1755, y: 1880, w: 330, h: 70 }, 4, 1); C.layer(ring, 1755, py - 38, null);
  // slip: front and rear pairs
  const dx = hood ? 195 : 0, yF = hood ? 1800 : 1942, yR = hood ? 1866 : 2022;
  for (const [row, y, i] of [['F', yF, 0], ['R', yR, 2]]) { const base = row === 'F' ? 1950 : 2030, d = await trace({ view: 'drop' + row, row, sg: st.drops[i] + st.drops[i + 1] ? 1.0 : 0.38, clamp: st.drops[i] + st.drops[i + 1] ? 0.5 : 0.19, drops: [0, 1].map((k) => ({ n: st.drops[i + k], h: st.dh })) }, { x: 2230, y: base - 56, w: 200, h: 72 }, 4, 1); C.layer(d, 2230 + dx, y - 56, null); }
  { const cx = 2330 + dx, y = hood ? 1825 : yF - 62; C.seg(cx - 9, y + 9, cx, y, 2.2, STEEL); C.seg(cx, y, cx + 9, y + 9, 2.2, STEEL); }
  // the car's brand logo, held under the static cap
  { const w = hood ? 300 : 340, s = w / 966, L = 0.185; C.image('assets/logos/porsche_dial.png', Math.round((hood ? 1400 : 1510) - w / 2), hood ? 1868 : 2042, s, 1, { x: 29, y: 29, w: 966, h: 70 }, [L, L, L * 1.05]); }
  if (st.seam || st.cue) C.bloom();
  C.save(path.join(dir, `r6_1_${name}_art.png`));
  return C;
}
module.exports = { art, STATES, CROP, LIM, SH, ST1 };
if (require.main === module) { const [n, d] = process.argv.slice(2), t = Date.now(); (async () => { for (const k of n === 'all' ? Object.keys(STATES) : n.split(',')) { await art(k, d); console.log(k, ((Date.now() - t) / 1000).toFixed(1) + ' s'); } })().catch((e) => { console.error(e); process.exit(1); }); }
