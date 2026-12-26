// Board hardware: pose of the well under a load, and the traced picture of hoop, lens and ball for that pose.
const fs = require('fs'), path = require('path'), zlib = require('zlib'), crypto = require('crypto'), cp = require('child_process');
const E = Math.exp(-0.5), rad = Math.PI / 180;
const ease = (g, slope, lim) => lim * (1 - Math.exp((-slope * g) / lim));
// felt force: a right turn (glat > 0) throws everything left, braking (glong < 0) throws it ahead
function pose(v, glat, glong) {
  const gx = -glat, gz = -glong, k = v.s / 150, G = Math.hypot(gx, gz), D = Math.min(64 * k, (48 + 16 * G) * k);
  const wz = gz > 0 ? ease(gz, 0.5 * v.s, v.slide[0]) : -ease(-gz, 0.5 * v.s, v.slide[1]);
  const far = 60 * (1 - Math.pow(0.25, Math.abs(gx)));                                 // px beside the gear: 45 at 1 g, never past 60
  const wx = (Math.sign(gx) * far * (v.Zc + wz + v.s)) / v.f;
  const lx = Math.sign(gx) * ease(Math.abs(gx), v.lean[0], v.lean[1]), lz = gz > 0 ? ease(gz, v.lean[0], v.lean[2]) : -ease(-gz, v.lean[0], v.lean[3]);
  const tx = (Math.tan(lx * rad) * v.s) / (D * E), tz = (Math.tan(lz * rad) * v.s) / (D * E);
  const p = { D, wx, wz, tx, tz, lx, lz, far: Math.sign(gx) * far };
  // the lowest point of the leaning dent: tau = q (1 + tau q), q in rim radii along the force
  const T = Math.hypot(tx, tz), q = T < 1e-4 ? T : (Math.sqrt(1 + 4 * T * T) - 1) / (2 * T);
  p.lx0 = wx + (T ? (q * v.s * tx) / T : 0); p.lz0 = v.Zc + wz + (T ? (q * v.s * tz) / T : 0); p.q = q;
  p.low = sheet(v, p, p.lx0, p.lz0); p.R = (v.ball * v.Zc) / v.f;                       // the ball's radius in floor units
  // the hoop: a stiff circle in the leaning plane
  const c = [wx, -D * E, v.Zc + wz], ax = (-D * E * tx) / v.s, az = (-D * E * tz) / v.s, nl = Math.hypot(ax, 1, az), n = [-ax / nl, 1 / nl, -az / nl];
  let u = [1 - n[0] * n[0], -n[0] * n[1], -n[0] * n[2]]; const ul = Math.hypot(...u); u = u.map((q) => q / ul);
  let w = [u[1] * n[2] - u[2] * n[1], u[2] * n[0] - u[0] * n[2], u[0] * n[1] - u[1] * n[0]]; if (w[2] < 0) w = w.map((q) => -q);
  Object.assign(p, { c, n, u, w }); return p;
}
function sheet(v, p, X, Z) { const a = (X - p.wx) / v.s, b = (Z - v.Zc - p.wz) / v.s; return -p.D * (1 + p.tx * a + p.tz * b) * Math.exp(-(a * a + b * b) / 2); }
// a point of the hoop: th 0 nearest the driver, right side positive, r beside the circle, up above the sheet
const hoop = (v, p, th, r = 0, up = 0) => [0, 1, 2].map((i) => p.c[i] + (v.s + r) * (p.u[i] * Math.sin(th) - p.w[i] * Math.cos(th)) + up * p.n[i]);
const toScreen = (v, [X, Y, Z]) => [1920 + (v.f * X) / Z, v.H + (v.f * (v.h - Y)) / Z];

const lin = (h) => [1, 3, 5].map((i) => { const c = parseInt(h.slice(i, i + 2), 16) / 255; return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); });
const enc = (c) => (c <= 0.0031308 ? 12.92 * c : 1.055 * Math.pow(c, 1 / 2.4) - 0.055);
const LAMPS = [
  '-45 38 16 9 9 8.9 8.6 -8', process.env.BACK || '12 17 24 7 3 3 3.1 0', '176 78 34 8 .85 .88 .95 6', '55 16 2.2 15 6 6.8 8 0', '-115 10 3 20 1.6 1.45 1.25 0',
];
// opt: { fill(th) -> linear radiance, cup [r,g,b], cupk [4], jewel level, gap [centre, half], win [x,y,w,h], zoom, spp }
function sceneText(v, p, o) {
  const N = 1024, lut = []; for (let i = 0; i < N; i++) { const th = ((i + 0.0) / (N - 1)) * 2 * Math.PI - Math.PI; lut.push(...o.fill(th).map((x) => +x.toFixed(4))); }
  const L = [`win ${o.win.join(' ')} ${o.zoom || 1} ${o.spp || 128}`, `cam ${v.f} ${v.H} ${v.h}`, `well ${v.Zc} ${v.s} ${p.D} ${p.wx} ${p.wz} ${p.tx} ${p.tz}`, `ball ${p.lx0} ${p.low + p.R} ${p.lz0} ${p.R}`,
    `sheet ${v.cell} ${(o.phase || [0, 0]).join(' ')} ${o.line ?? 0.05} ${o.thread || 60}`, `cup ${(o.cup || [0, 0, 0]).join(' ')}`, `cupk ${(o.cupk || [0, 0, 0, 0]).join(' ')}`, `jewel ${o.jewel || 0} 1 1 1 ${v.jewelU}`, `tube ${v.tube} ${v.hoop.join(' ')}`, `lut ${lut.join(' ')}`];
  if (o.gap) L.push(`gap ${o.gap.join(' ')}`); if (o.clip) L.push(`clip ${o.clip.join(' ')}`);
  for (const l of o.lamps || (process.env.LV ? LAMPS.map((q, i) => (i === 2 ? process.env.LV : q)) : LAMPS)) L.push('lamp ' + l);
  return L.join('\n') + '\n';
}
const CACHE = path.join(__dirname, 'trace', 'cache'); fs.mkdirSync(CACHE, { recursive: true });
const VER = crypto.createHash('md5').update(fs.readFileSync(path.join(__dirname, 'trace', 'gwtrace.rs'))).digest('hex').slice(0, 6);
function traceAll(scenes) { // [{v,p,o}] -> raw buffers; only what is new is traced
  const jobs = scenes.map(({ v, p, o }) => { const t = sceneText(v, p, o), id = crypto.createHash('md5').update(t).digest('hex').slice(0, 14) + VER, raw = path.join(CACHE, id + '.raw'), sc = path.join(CACHE, id + '.txt'); if (!fs.existsSync(raw)) fs.writeFileSync(sc, t + `out ${raw.replace(/\\/g, '/')}\n`); return { raw, sc }; });
  const todo = [...new Set(jobs.filter((j) => !fs.existsSync(j.raw)).map((j) => j.sc))];
  if (todo.length) { const os = require('os'), was = os.getPriority(); os.setPriority(10); /* the tracer starts below normal priority: card jobs and builds go first */ const r = cp.spawnSync(path.join(__dirname, 'trace', 'gwtrace.exe'), todo, { stdio: ['ignore', 'inherit', 'pipe'], env: { ...process.env, THREADS: process.env.THREADS || '10' } }); os.setPriority(was); if (r.status) throw new Error(String(r.stderr)); const t = String(r.stderr).trim().split('\n'); console.log(`traced ${todo.length}: ${t.map((l) => l.split(' spp ')[1]).join(', ')}`); }
  return jobs.map((j) => fs.readFileSync(j.raw));
}
// on the limiter only the lamp itself flashes: its light in the ball, the seat's rim and the hoop stays at the level of the dark half (Lead · Design, 2026-12-22 23:32 UTC)
const LAMP_DARK = 0.34;
function trace(scenes) {
  const lit = scenes.map((s, i) => [s, i]).filter(([s]) => (s.o.jewel || 0) > 1), raws = traceAll([...scenes, ...lit.map(([s]) => ({ ...s, o: { ...s.o, jewel: LAMP_DARK } }))]);
  lit.forEach(([{ v, p, o }, i], n) => {
    const on = raws[i], dark = Buffer.from(raws[scenes.length + n]), w = on.readUInt32LE(0), h = on.readUInt32LE(4), z = o.zoom || 1, k = v.jewelU / 33, C = toScreen(v, hoop(v, p, Math.PI, 0, 9 * k)), R = toScreen(v, hoop(v, p, Math.PI - (30 * k) / v.s, 0, 9 * k)), rx = Math.abs(R[0] - C[0]), hi = toScreen(v, hoop(v, p, Math.PI, 0, 24 * k)), lo = toScreen(v, hoop(v, p, Math.PI, -30 * k, 2 * k)), up = C[1] - Math.min(hi[1], lo[1]) + 1, dn = Math.max(hi[1], lo[1]) - C[1] + 1;
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const dx = (o.win[0] + (x + 0.5) / z - C[0]) / rx, Y = o.win[1] + (y + 0.5) / z - C[1], dy = Y < 0 ? Y / up : Y / dn; if (dx * dx + dy * dy <= 1) { const a = 8 + (y * w + x) * 28; on.copy(dark, a, a, a + 28); } }
    raws[i] = dark;
  });
  return raws.slice(0, scenes.length);
}
// the soft fill of the hoop, traced on its own: it does not know the revs, so a pose is traced once
const VERF = crypto.createHash('md5').update(fs.readFileSync(path.join(__dirname, 'trace', 'gwfill.rs'))).digest('hex').slice(0, 6);
function fill(scenes) {
  const jobs = scenes.map(({ v, p, o }) => { const t = sceneText(v, p, { ...o, spp: 16, fill: () => [0, 0, 0], jewel: 0, cup: null, cupk: null, line: 0, phase: [0, 0], lamps: [] }), id = 'f' + crypto.createHash('md5').update(t).digest('hex').slice(0, 13) + VERF, raw = path.join(CACHE, id + '.raw'), sc = path.join(CACHE, id + '.txt'); if (!fs.existsSync(raw)) fs.writeFileSync(sc, t + `out ${raw.replace(/\\/g, '/')}\n`); return { raw, sc }; });
  const todo = [...new Set(jobs.filter((j) => !fs.existsSync(j.raw)).map((j) => j.sc))];
  if (todo.length) { const os = require('os'), was = os.getPriority(); os.setPriority(10); const r = cp.spawnSync(path.join(__dirname, 'trace', 'gwfill.exe'), todo, { stdio: ['ignore', 'inherit', 'pipe'], env: { ...process.env, THREADS: process.env.THREADS || '3' } }); os.setPriority(was); if (r.status) throw new Error(String(r.stderr)); const t = String(r.stderr).trim().split('\n'); console.log(`fill ${todo.length}: ${t.map((l) => l.split(' spp ')[1]).join(', ')}`); }
  return jobs.map((j) => fs.readFileSync(j.raw));
}
const knee = (x, a, m) => (x <= a ? x : a + (m - a) * (1 - Math.exp(-(x - a) / (m - a))));
// lamps stay under the caps of unlit parts; the tube's light goes white where it is strongest, as on film
function develop(raw, { a = 0.12, m = 0.35, exposure = 1, glow = 1, top = 0, fill = null, fillBy = 0.2 } = {}) {
  const w = raw.readUInt32LE(0), h = raw.readUInt32LE(4), F = new Float32Array(raw.buffer.slice(raw.byteOffset + 8, raw.byteOffset + 8 + w * h * 28)), px = Buffer.alloc(w * h * 4), lum = [], B = fill ? new Float32Array(fill.buffer.slice(fill.byteOffset + 8, fill.byteOffset + 8 + w * h * 28)) : null;
  for (let i = 0; i < w * h; i++) {
    const q = F.subarray(i * 7, i * 7 + 7), al = Math.min(1, q[6]); if (al < 0.004) continue;
    const l = [0, 1, 2].map((c) => ((q[c] + (B ? B[i * 7 + c] * fillBy : 0)) / al) * exposure), t = [0, 1, 2].map((c) => (q[3 + c] / al) * glow), M = Math.max(...l, 1e-9), k = knee(M, a, m) / M;
    const T = Math.max(...t), hot = Math.min(1, Math.max(0, (T - 2.2) / 6)); let tt = t.map((c) => 1 - Math.exp(-(c + (T - c) * 0.75 * hot * hot * (3 - 2 * hot))));
    // below the shift zone the glass gives at most `top` of the screen's light, evenly from its core to its flanks; amber (the tear's alarm) keeps its own level
    if (top && T > 1e-4) { const L = 0.2126 * tt[0] + 0.7152 * tt[1] + 0.0722 * tt[2], am = Math.min(1, Math.max(0, (2 * (t[0] - t[2])) / (t[0] + t[2] + 1e-6))), lim = top + (0.85 - top) * am, s = lim / 0.5, x = Math.min(1, Math.max(0, (L / s - 0.08) / 0.24)), u = (L / s) * (1 + 0.28 * x * x * (3 - 2 * x)), v = u < 0.42 ? u : 0.42 + 0.08 * (1 - Math.exp(-(u - 0.42) / 0.08)); tt = tt.map((c) => (c * v * s) / Math.max(L, 1e-9)); }
    const o = [0, 1, 2].map((c) => 1 - (1 - l[c] * k) * (1 - tt[c]));
    for (let c = 0; c < 3; c++) px[i * 4 + c] = Math.round(255 * Math.min(1, enc(o[c]))); px[i * 4 + 3] = Math.round(255 * al);
    if (al > 0.9 && T < 0.02) lum.push(0.2126 * l[0] * k + 0.7152 * l[1] * k + 0.0722 * l[2] * k);
  }
  lum.sort((x, y) => x - y); const at = (q) => (lum.length ? lum[Math.floor(q * (lum.length - 1))] : 0);
  return { w, h, px, unlit: { n: lum.length, p50: at(0.5), p95: at(0.95), max: at(1) } };
}
const CRC = (() => { const t = new Uint32Array(256); for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t[n] = c >>> 0; } return (b) => { let c = 0xffffffff; for (const x of b) c = t[(c ^ x) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; }; })();
function png({ w, h, px }) { const ch = (t, d) => { const b = Buffer.alloc(12 + d.length); b.writeUInt32BE(d.length, 0); b.write(t, 4, 'latin1'); d.copy(b, 8); b.writeUInt32BE(CRC(b.subarray(4, 8 + d.length)), 8 + d.length); return b; }; const hd = Buffer.alloc(13); hd.writeUInt32BE(w, 0); hd.writeUInt32BE(h, 4); hd[8] = 8; hd[9] = 6; const r = Buffer.alloc(h * (1 + w * 4)); for (let y = 0; y < h; y++) px.copy(r, y * (1 + w * 4) + 1, y * w * 4, (y + 1) * w * 4); return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), ch('IHDR', hd), ch('IDAT', zlib.deflateSync(r, { level: 7 })), ch('IEND', Buffer.alloc(0))]); }
module.exports = { pose, sheet, hoop, toScreen, trace, fill, develop, png, lin, enc, ease, E, rad, LAMPS };
