// PaganiHorologerie board v4.0, hardware layer (dash thread, 2026-12-22).
// The binnacle redrawn from the daylight photos of real Utopias (references\views_2026-12-22, SOURCES.md):
// one crescent arc over the screen with a carbon brow, warning-light windows, vertical machined lines, smooth dark collars with a
// thin polished lip, a flat spun silver centre with a bevel and two screws, a crossbar through the screen, two button lobes and the
// crescent cut-out below. Proportions are fractions of L, the outside diameter of the dial's polished lip (376 px here).
// This is a drawing with simple studio shading, not the render: plate v7 is built in Blender from the same numbers.
import fs from 'node:fs';
import zlib from 'node:zlib';

export const W = 1440, H = 560;
export const G = {
  TL: [261, 337], TR: [1179, 337],
  ring: 168, wall: 176, lip: 188, cone: 196, groove: 199,      // the dial, outside of the printed ring
  centre: 96, step: 82, hub: 29, port: [0, 112.2], portR: 52,   // the dial, inside it
  btn: [86, 512], btnR: 30, lobe: 45,
  arch: { x: 720, top: 20 }, brow: 17,
  lobeC: [250, 332], lobeR: 222,
  cut: { top: 500, r: 680 }, base: 554,
  screen: { x0: 499, x1: 941, top: 54, corner: 74, y1: 480, r: 22, rb: 12 },
  bar: [140, 151],
  win: { x0: 330, x1: 452, gap: 27, r: 14, rb: 9 },
  pitch: 8,
};
const { sqrt, sin, cos, atan2, abs, max, min, PI, exp, hypot, floor } = Math;

// ---- paths of arcs and lines, all tangent to each other, with an exact signed distance (positive inside) ----
const TAU = 2 * PI, norm = a => ((a % TAU) + TAU) % TAU;
const arcTo = (c, r, p0, p1, cw, convex) => ({ c, r, a0: atan2(p0[1] - c[1], p0[0] - c[0]), a1: atan2(p1[1] - c[1], p1[0] - c[0]), cw, convex, p0, p1 });
const line = (p0, p1) => ({ p0, p1, line: true });
function sd(path, x, y) {
  let best = 1e9, sign = 1;
  for (const e of path) {
    let d, s;
    if (e.line) {
      const dx = e.p1[0] - e.p0[0], dy = e.p1[1] - e.p0[1], L = hypot(dx, dy);
      const t = max(0, min(1, ((x - e.p0[0]) * dx + (y - e.p0[1]) * dy) / (L * L)));
      d = hypot(x - e.p0[0] - t * dx, y - e.p0[1] - t * dy);
      s = (dx * (y - e.p0[1]) - dy * (x - e.p0[0])) >= 0 ? 1 : -1;   // clockwise on screen (y down): inside is to the right
    } else {
      const vx = x - e.c[0], vy = y - e.c[1], q = hypot(vx, vy), a = atan2(vy, vx);
      const span = e.cw ? norm(e.a1 - e.a0) : norm(e.a0 - e.a1), off = e.cw ? norm(a - e.a0) : norm(e.a0 - a);
      if (off <= span) { d = abs(q - e.r); s = (e.convex ? q <= e.r : q >= e.r) ? 1 : -1; }
      else { const d0 = hypot(x - e.p0[0], y - e.p0[1]), d1 = hypot(x - e.p1[0], y - e.p1[1]); d = min(d0, d1); s = (e.convex ? q <= e.r : q >= e.r) ? 1 : -1; }
    }
    if (d < best) { best = d; sign = s; }
  }
  return best * sign;
}
const towards = (a, b, r) => { const d = hypot(b[0] - a[0], b[1] - a[1]); return [a[0] + (b[0] - a[0]) / d * r, a[1] + (b[1] - a[1]) / d * r]; };
const mirror = path => path.map(e => e.line
  ? line([W - e.p1[0], e.p1[1]], [W - e.p0[0], e.p0[1]])
  : arcTo([W - e.c[0], e.c[1]], e.r, [W - e.p1[0], e.p1[1]], [W - e.p0[0], e.p0[1]], e.cw, e.convex)).reverse();

// The arch over the screen, tangent to both dial lobes: Ra = (dx² + v² − ρ²) / (2v − 2ρ).
const [lx, ly] = G.lobeC, rho = G.lobeR, dxA = G.arch.x - lx, vA = ly - G.arch.top;
export const RA = (dxA * dxA + vA * vA - rho * rho) / (2 * vA - 2 * rho), YA = G.arch.top + RA;
const A = [G.arch.x, YA];
const RB = 2140;                                                              // the brow's top edge
export const archY = (x, off = 0) => YA - sqrt((RA - off) ** 2 - (x - G.arch.x) ** 2);

export const outline = (() => {
  const f = 24, B = G.btn, rb = G.lobe, C = G.lobeC;
  const T1 = towards(A, C, RA);                                           // arch meets the dial lobe
  const d = hypot(B[0] - C[0], B[1] - C[1]), a = rho + f, b = rb + f;
  const th = Math.acos((d * d + a * a - b * b) / (2 * d * a)), base = atan2(B[1] - C[1], B[0] - C[0]);
  const at = ang => [C[0] + a * cos(ang), C[1] + a * sin(ang)];
  const F = at(base + th), N = at(base - th);                             // the waist above the button lobe, the notch below it
  const rm = G.cut.r, M = [720, G.cut.top + rm], k = 40;                  // the cut-out under the screen and its corner
  const ky = G.base - k, kd = rm + k, kx = 720 - sqrt(kd * kd - (M[1] - ky) ** 2), K = [kx, ky];
  const half = [
    arcTo(M, rm, [720, G.cut.top], towards(M, K, rm), false, false),
    arcTo(K, k, towards(K, M, k), [K[0], G.base], true, true),
    line([K[0], G.base], [C[0], G.base]),
    arcTo(C, rho, [C[0], G.base], towards(C, N, rho), true, true),
    arcTo(N, f, towards(N, C, f), towards(N, B, f), false, false),
    arcTo(B, rb, towards(B, N, rb), towards(B, F, rb), true, true),
    arcTo(F, f, towards(F, B, f), towards(F, C, f), false, false),
    arcTo(C, rho, towards(C, F, rho), T1, true, true),
    arcTo(A, RA, T1, [720, G.arch.top], true, true),
  ];
  return [...half, ...mirror(half)];
})();

export const screen = (() => {
  const s = G.screen, half = (s.x1 - s.x0) / 2, sag = s.corner - s.top, R = (half * half + sag * sag) / (2 * sag), c = [720, s.top + R];
  const K = [s.x0 + s.r, c[1] - sqrt((R - s.r) ** 2 - (s.x0 + s.r - 720) ** 2)], Q = [s.x0 + s.rb, s.y1 - s.rb];
  const left = [line([720, s.y1], [Q[0], s.y1]), arcTo(Q, s.rb, [Q[0], s.y1], [s.x0, Q[1]], true, true), line([s.x0, Q[1]], [s.x0, K[1]]),
    arcTo(K, s.r, [s.x0, K[1]], towards(K, c, -s.r), true, true), arcTo(c, R, towards(K, c, -s.r), [720, s.top], true, true)];
  return [...left, ...mirror(left)];
})();

// The warning-light window: under the arch, left of the screen, its lower corner cut by the dial's collar.
export const winL = (() => {
  const w = G.win, D = G.TL, rd = G.groove + 5, rt = RA - w.gap, r = w.r, q = w.rb;
  const topFil = (x) => [x, YA - sqrt((rt - r) ** 2 - (x - 720) ** 2)], dialFil = (x, k) => [x, D[1] - sqrt((rd + k) ** 2 - (x - D[0]) ** 2)];
  const a = topFil(w.x0 + r), b = topFil(w.x1 - r), c = dialFil(w.x1 - q, q), d = dialFil(w.x0 + 6, 6);
  return [
    arcTo(A, rt, towards(A, a, rt), towards(A, b, rt), true, true), arcTo(b, r, towards(A, b, rt), [w.x1, b[1]], true, true),
    line([w.x1, b[1]], [w.x1, c[1]]), arcTo(c, q, [w.x1, c[1]], towards(c, D, q), true, true),
    arcTo(D, rd, towards(D, c, rd), towards(D, d, rd), false, false), arcTo(d, 6, towards(d, D, 6), [w.x0, d[1]], true, true),
    line([w.x0, d[1]], [w.x0, a[1]]), arcTo(a, r, [w.x0, a[1]], towards(A, a, rt), true, true),
  ];
})();
export const winR = mirror(winL);

// ---- shading: a dark studio, one graded key softbox upper left, a strip over the arch and a low kicker lower right ----
const dir = (az, el) => [cos(el * PI / 180) * cos(az * PI / 180), cos(el * PI / 180) * sin(az * PI / 180), sin(el * PI / 180)];
const swing = { 0: -135, 1: -160, 2: -110 };
function lights(key) {
  return [
    { d: dir(swing[key], 38), w: 17, i: 1.0 }, { d: dir(-92, 26), w: 12, i: 0.42 },
    { d: dir(swing[key] + 180, 16), w: 12, i: 0.30 }, { d: dir(178, 20), w: 9, i: 0.22 },
  ];
}
const deg = v => Math.acos(max(-1, min(1, v))) * 180 / PI;
function env(r, rough, L) {                                                // reflected light, softened by the roughness
  let e = 0.006 + 0.012 * (1 - r[2]); const soft = 5 + 62 * rough, g = 1 / (1 + 5.5 * rough);
  for (const l of L) { const a = deg(r[0] * l.d[0] + r[1] * l.d[1] + r[2] * l.d[2]); e += l.i * g / (1 + exp((a - l.w) / (soft * 0.32))); }
  return e;
}
const reflect = n => [2 * n[2] * n[0], 2 * n[2] * n[1], 2 * n[2] * n[2] - 1];
const tilt = (gx, gy, a) => { const s = sin(a), c = cos(a); return [gx * s, gy * s, c]; };   // leaning a radians toward (gx, gy)
const wrap = a => { a = ((a + PI) % TAU + TAU) % TAU - PI; return a; };
const cone = (phi, at, width) => { const d = abs(wrap(phi - at)); return exp(-((d / width) ** 2)); };
const spun = (phi, key) => {                                               // the turned-metal bow tie: two fans toward the key, two faint ones across
  const k = swing[key] * PI / 180;
  return 0.18 + 0.82 * (cone(phi, k, 0.34) + 0.75 * cone(phi, k + PI, 0.30)) + 0.16 * (cone(phi, k + PI / 2 + 0.25, 0.22) + cone(phi, k - PI / 2 + 0.25, 0.22));
};
const mix = (a, b, t) => a + (b - a) * t, step = (a, b, x) => { const t = max(0, min(1, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
const knee = (v, a, b) => v <= a ? v : a + (b - a) * (1 - exp(-(v - a) / (b - a)));
const TI = [0.93, 0.95, 1.0], ALU = [0.97, 0.98, 1.0], DARK = [0.80, 0.86, 1.0];
const grey = (v, c = ALU) => [v * c[0], v * c[1], v * c[2]];

function edgeLip(d, gx, gy, L, w = 6) {                                     // a rounded polished edge: rolls from upright at the edge to flat w px in
  const t = max(0, min(1, d / w)), a = (1 - t) * 1.25; return env(reflect(tilt(-gx, -gy, a)), 0.12, L) * 1.1 + 0.01;
}
// film-grade opening lip, read outwards from the hole: black wall, bright land, dark ledge, roll up to the face
function openingLip(o, gx, gy, L) {
  if (o < 1.4) return 0.001;
  if (o < 2.6) return env(reflect(tilt(gx, gy, 0.5)), 0.12, L) * 0.55 + 0.02;
  if (o < 5.0) return 0.010 + 0.03 * env(reflect(tilt(gx, gy, 0.15)), 0.4, L);
  const t = (o - 5.0) / 6.0; return env(reflect(tilt(gx, gy, (1 - t) * 1.0)), 0.14, L) * 1.0 + 0.012;
}

function dial(px, py, C, key, L, out) {
  const x = px - C[0], y = py - C[1], r = hypot(x, y), phi = atan2(y, x), gx = x / (r || 1), gy = y / (r || 1);
  if (r > G.groove) return false;
  let v, c = ALU;
  if (r > G.cone) { v = 0.0015; }
  else if (r > G.lip) { v = env(reflect(tilt(gx, gy, 1.05)), 0.10, L) * 0.42 + 0.004; c = DARK; }                       // the dark polished collar, falling away
  else if (r > G.wall) { const t = (r - G.wall) / (G.lip - G.wall); v = env(reflect(tilt(gx, gy, mix(-0.95, 0.95, t))), 0.08, L) * 1.35 + 0.012; }   // the thin bright lip
  else if (r > G.ring) { const t = (r - G.ring) / (G.wall - G.ring); v = (0.018 + 0.10 * env(reflect(tilt(gx, gy, -0.85)), 0.35, L)) * mix(0.35, 1, t); }   // satin wall down to the print
  else {
    const qx = x - G.port[0], qy = y - G.port[1], q = hypot(qx, qy);
    if (q < G.portR) {                                                                                          // the porthole: polished rim, dark plate, hole
      const hx = qx / (q || 1), hy = qy / (q || 1);
      if (q > G.portR - 4) { const t = (q - G.portR + 4) / 4; v = env(reflect(tilt(hx, hy, mix(-0.9, 0.9, t))), 0.1, L) * 0.55; }
      else v = q > 44 ? 0.004 + 0.012 * spun(atan2(qy, qx), key) : 0.0012;
    } else if (r > G.centre + 2) { v = (0.0055 + 0.013 * spun(phi, key)) * mix(0.6, 1, step(0, 7, r - G.centre - 2)); }                 // satin-black printed ring
    else if (r > G.centre) v = 0.0008;                                                                          // shadow gap round the silver centre
    else if (r > G.centre - 7) { const t = (r - G.centre + 7) / 7; v = env(reflect(tilt(gx, gy, mix(0.35, 0.95, t))), 0.07, L) * 0.85; }  // its polished bevel
    else if (abs(r - G.step) < 1.1) v = 0.004;                                                                  // the turned step the screws sit on
    else {
      v = 0.020 + 0.145 * spun(phi, key) * (r > G.step ? 0.8 : 1);                                               // spun silver, a graded bow tie
      v *= mix(1, 0.55, step(70, 20, r) * step(-0.2, 0.9, cos(phi - 0.8)));
      for (const s of [-1, 1]) {                                                                                 // the two screws, 9 and 3 o'clock
        const sx = x - s * (G.step + 2.5), sr = hypot(sx, y);
        if (sr < 7.4) { const slot = abs(sx * cos(0.6 * s) + y * sin(0.6 * s)) < 0.9; v = sr > 6.2 ? 0.003 : slot ? 0.002 : 0.03 + 0.20 * env(reflect(tilt(sx / (sr || 1), y / (sr || 1), sr / 6.2 * 0.7)), 0.1, L); }
      }
    }
  }
  out[0] = v * c[0]; out[1] = v * c[1]; out[2] = v * c[2]; out[3] = 1; return true;
}

function sample(px, py, key, L, out) {
  const m = px > 720, x = px, y = py;
  // the carbon brow: over the arch, thinning to its two screws
  const ex = abs(x - 720), EX = 508;
  if (ex < EX) {
    const lo = archY(x) + 3, hi = 2.5 + RB - sqrt(RB * RB - ex * ex), th = lo - hi, t = (lo - y) / th;
    const q = 15, over = max(0, ex - (EX - q)), dyc = max(0, abs(y - (lo + hi) / 2) - (th / 2 - q));       // its rounded ends
    if (t > 0 && t < 1 && !(over > 0 && dyc > 0 && hypot(over, dyc) > q)) {
      const roll = sin(t * PI), nY = cos(t * PI);
      const tw = (floor((x + y) / 5) + floor((x - y) / 5)) & 1;
      let v = 0.005 + (tw ? 0.0075 : 0) * roll + 0.09 * env(reflect(tilt(0, -1, nY * -1.1)), 0.06, L) + 0.13 * exp(-(((t - 0.74) / 0.07) ** 2)) * (0.3 + 0.7 * exp(-(((x - 430) / 330) ** 2)));
      out[0] = v; out[1] = v * 1.02; out[2] = v * 1.08; out[3] = 1; return;
    }
  }
  if (dial(px, py, m ? G.TR : G.TL, key, L, out)) return;
  const d = sd(outline, x, y);
  if (d < -4) { out[0] = out[1] = out[2] = out[3] = 0; return; }
  if (d < 0) { const v = 0.0035; out[0] = out[1] = out[2] = v; out[3] = 1; return; }                             // the side wall, black
  const grad = (path, f) => { const e = 0.35, gx = sd(path, x + e, y) - sd(path, x - e, y), gy = sd(path, x, y + e) - sd(path, x, y - e), n = hypot(gx, gy) || 1; return [gx / n, gy / n]; };
  // buttons
  const bx = m ? W - G.btn[0] : G.btn[0], b = [x - bx, y - G.btn[1]], br = hypot(b[0], b[1]);
  if (br < G.btnR) {
    const gx = b[0] / (br || 1), gy = b[1] / (br || 1), ph = atan2(b[1], b[0]); let v;
    if (br > 26.5) v = 0.0012; else if (br > 22.5) v = env(reflect(tilt(gx, gy, mix(0.2, 1.0, (br - 22.5) / 4))), 0.08, L) * 0.7; else v = 0.020 + 0.15 * spun(ph, key);
    out[0] = v * ALU[0]; out[1] = v * ALU[1]; out[2] = v * ALU[2]; out[3] = 1; return;
  }
  // the screen and its crossbar
  if (x > 480 && x < 960) {
    const s = sd(screen, x, y);
    if (s > 0) {
      const [b0, b1] = G.bar;
      if (y > b0 && y < b1) { const t = (y - b0) / (b1 - b0), v = env(reflect(tilt(0, 1, mix(-1.05, 1.05, t))), 0.13, L) * 0.62 * mix(0.55, 1, exp(-(((x - 600) / 190) ** 2))) + 0.012; const e = min(x - G.screen.x0, G.screen.x1 - x); out[0] = v * step(0, 5, e); out[1] = out[0]; out[2] = v * 1.02 * step(0, 5, e); out[3] = 1; return; }
      out[0] = out[1] = out[2] = 0; out[3] = 1; return;
    }
    if (s > -11) { const [gx, gy] = grad(screen); const v = openingLip(-s, gx, gy, L); out[0] = v * TI[0]; out[1] = v * TI[1]; out[2] = v * TI[2]; out[3] = 1; return; }
  }
  // the warning-light windows
  const w = m ? winR : winL, wx = m ? W - x : x;
  if (wx > 312 && wx < 470 && y < 300) {
    const s = sd(w, x, y);
    if (s > 0) { const v = 0.0008 + 0.0075 * step(26, 3, s) * step(0.2, 1, 1 - y / 260); out[0] = out[1] = out[2] = v; out[3] = 1; return; }
    if (s > -9) { const [gx, gy] = grad(w); const v = openingLip(-s * 11 / 9, gx, gy, L); out[0] = v * TI[0]; out[1] = v * TI[1]; out[2] = v * TI[2]; out[3] = 1; return; }
  }
  // screws: at the brow's ends and at the corners of the cut-out
  for (const [sx, sy, sr] of [[238, 119, 8.5], [462, 519, 7.5]]) {
    const qx = x - (m ? W - sx : sx), qy = y - sy, q = hypot(qx, qy);
    if (q < sr + 2) {
      const hex = max(abs(qx), abs(qx * 0.5 + qy * 0.866), abs(qx * 0.5 - qy * 0.866));
      const v = q > sr ? 0.002 : hex < sr * 0.42 ? 0.002 : env(reflect(tilt(qx / (q || 1), qy / (q || 1), q / sr * 0.9)), 0.1, L) * 0.55 + 0.02;
      out[0] = v; out[1] = v; out[2] = v * 1.03; out[3] = 1; return;
    }
  }
  // the machined face: vertical lines, 8 px pitch, each a shallow rib with a dark groove; darker beside the collars and openings
  const u = (((x - 720) / G.pitch) % 1 + 1) % 1, k = 0.78;
  const falloff = mix(1.0, 0.42, step(0, 1250, hypot(x - 250, (y - 60) * 1.6)));
  let v;
  if (u > k) v = 0.012; else { const a = mix(-0.55, 0.55, u / k); v = 0.034 + 1.15 * env(reflect(tilt(1, -0.25, a)), 0.30, L); }
  const near = min(hypot(x - G.TL[0], y - G.TL[1]), hypot(x - G.TR[0], y - G.TR[1])) - G.groove;
  v *= falloff * mix(0.35, 1, step(0, 15, near));
  if (d < 7) { const [gx, gy] = grad(outline); v = mix(edgeLip(d, gx, gy, L), v, step(4.5, 7, d)); }
  out[0] = v * TI[0]; out[1] = v * TI[1]; out[2] = v * TI[2]; out[3] = 1;
}

const crcT = (() => { const t = new Uint32Array(256); for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t[n] = c >>> 0; } return t; })();
const crc = b => { let c = 0xffffffff; for (const v of b) c = crcT[(c ^ v) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
const chunk = (type, data) => { const b = Buffer.alloc(12 + data.length); b.writeUInt32BE(data.length, 0); b.write(type, 4, 'ascii'); data.copy(b, 8); b.writeUInt32BE(crc(b.subarray(4, 8 + data.length)), 8 + data.length); return b; };
export function png(w, h, rgba) {
  const raw = Buffer.alloc((w * 4 + 1) * h); for (let y = 0; y < h; y++) { raw[y * (w * 4 + 1)] = 0; Buffer.from(rgba.buffer, rgba.byteOffset + y * w * 4, w * 4).copy(raw, y * (w * 4 + 1) + 1); }
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr.set([8, 6, 0, 0, 0], 8);
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ihdr), chunk('IDAT', zlib.deflateSync(raw, { level: 6 })), chunk('IEND', Buffer.alloc(0))]);
}
// the hub: a satin, slightly domed cap with a polished bevel; its own sprite, never turned
export function hub(key) {
  const N = 72, ss = 4, L = lights(key), px = new Uint8ClampedArray(N * N * 4);
  for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
    let c = 0, a = 0;
    for (let j = 0; j < ss; j++) for (let i = 0; i < ss; i++) {
      const dx = x + (i + 0.5) / ss - N / 2, dy = y + (j + 0.5) / ss - N / 2, r = hypot(dx, dy); if (r > G.hub) continue;
      const gx = dx / (r || 1), gy = dy / (r || 1); let v;
      if (r > G.hub - 4) v = env(reflect(tilt(gx, gy, mix(0.35, 1.1, (r - G.hub + 4) / 4))), 0.07, L) * 0.8;
      else v = (0.030 + 0.20 * spun(atan2(dy, dx), key)) * mix(1, 0.8, r / G.hub) + 0.10 * env(reflect(tilt(gx, gy, r / G.hub * 0.28)), 0.3, L);
      c += knee(v, 0.12, 0.34); a++;
    }
    const k = (y * N + x) * 4; if (a) { const e = enc(c / a); px[k] = e; px[k + 1] = e; px[k + 2] = Math.min(255, e + 2); px[k + 3] = Math.round(255 * a / (ss * ss)); }
  }
  return png(N, N, px);
}
const enc = v => { v = max(0, min(1, v)); return Math.round(255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055)); };

export function render(key, scale = 1, ss = 3) {
  const w = W * scale, h = H * scale, px = new Uint8ClampedArray(w * h * 4), L = lights(key), o = [0, 0, 0, 0], n = ss * ss;
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    let r = 0, g = 0, b = 0, a = 0;
    for (let j = 0; j < ss; j++) for (let i = 0; i < ss; i++) { sample((x + (i + 0.5) / ss) / scale, (y + (j + 0.5) / ss) / scale, key, L, o); const q = o[3]; r += knee(o[0], 0.12, 0.34) * q; g += knee(o[1], 0.12, 0.34) * q; b += knee(o[2], 0.12, 0.34) * q; a += q; }
    const k = (y * w + x) * 4; if (a > 0) { px[k] = enc(r / a); px[k + 1] = enc(g / a); px[k + 2] = enc(b / a); } px[k + 3] = Math.round(255 * a / n);
  }
  return png(w, h, px);
}
if (process.argv[1] && process.argv[1].endsWith('hw50.mjs')) {
  const [dirOut, keys = '0', scale = '1'] = process.argv.slice(2); fs.mkdirSync(dirOut, { recursive: true });
  for (const k of keys.split(',')) { const t = Date.now(); fs.writeFileSync(`${dirOut}/hw_k${k}${scale === '1' ? '' : '@' + scale + 'x'}.png`, render(+k, +scale)); fs.writeFileSync(`${dirOut}/hub_k${k}.png`, hub(+k)); console.log('key', k, Date.now() - t, 'ms', 'Ra', RA.toFixed(1)); }
}
