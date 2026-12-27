// BionicSpaceframe board v3.1 generator: v3 with its lettering set by measurement (2026-12-22). Every
// text is placed by its cap middle, sized to clear the hexagon it stands in, and drawn in the inks the code uses.
// Structure and geometry are v3's. Node only (zlib built in).
// The printed structure is a 2x supersampled signed-distance field, smooth-unioned so members web into
// the nodes like a topology-optimised print, then shaded as a height field under one key light.
// Type and lamps are SVG on top. Coordinates are relative to the anchor (1920,1835); no clip-path.
// usage: node gen3.mjs <outDir>
import fs from 'node:fs';
import zlib from 'node:zlib';
const OUT = process.argv[2];
const AX = 1920, AY = 1835, X0 = -720, Y0 = -320, W = 1440, H = 560, SS = 2;
const WW = W * SS, HH = H * SS;
const rad = d => d * Math.PI / 180;
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
const lerp = (a, b, t) => a + (b - a) * t;

// ---------------------------------------------------------------- SDF primitives (local px)
const sdCircle = (cx, cy, r) => (x, y) => Math.hypot(x - cx, y - cy) - r;
const sdSeg = (ax, ay, bx, by, ra, rb = ra) => (x, y) => {
  const px = x - ax, py = y - ay, dx = bx - ax, dy = by - ay;
  const h = clamp((px * dx + py * dy) / (dx * dx + dy * dy || 1), 0, 1);
  return Math.hypot(px - dx * h, py - dy * h) - lerp(ra, rb, h);
};
const sdPoly = pts => (x, y) => {
  let d = Infinity, s = 1;
  for (let i = 0, j = pts.length - 1; i < pts.length; j = i++) {
    const ex = pts[j][0] - pts[i][0], ey = pts[j][1] - pts[i][1], wx = x - pts[i][0], wy = y - pts[i][1];
    const h = clamp((wx * ex + wy * ey) / (ex * ex + ey * ey), 0, 1);
    d = Math.min(d, (wx - ex * h) ** 2 + (wy - ey * h) ** 2);
    const c1 = y >= pts[i][1], c2 = y < pts[j][1], c3 = ex * wy > ey * wx;
    if ((c1 && c2 && c3) || (!c1 && !c2 && !c3)) s = -s;
  }
  return s * Math.sqrt(d);
};
const hex = (cx, cy, r) => Array.from({ length: 6 }, (_, k) => [cx + r * Math.cos(rad(k * 60)), cy + r * Math.sin(rad(k * 60))]);
const bbox = (pts, m) => [Math.min(...pts.map(p => p[0])) - m, Math.min(...pts.map(p => p[1])) - m, Math.max(...pts.map(p => p[0])) + m, Math.max(...pts.map(p => p[1])) + m];

// ---------------------------------------------------------------- field
function field() { return new Float32Array(WW * HH).fill(1e3); }
function stamp(F, fn, box, op, k = 0) {
  const x0 = Math.max(0, Math.floor((box[0] - X0) * SS)), x1 = Math.min(WW - 1, Math.ceil((box[2] - X0) * SS));
  const y0 = Math.max(0, Math.floor((box[1] - Y0) * SS)), y1 = Math.min(HH - 1, Math.ceil((box[3] - Y0) * SS));
  for (let j = y0; j <= y1; j++) for (let i = x0; i <= x1; i++) {
    const x = X0 + (i + 0.5) / SS, y = Y0 + (j + 0.5) / SS, n = j * WW + i, a = F[n], b = fn(x, y);
    if (op === 'u') { // smooth union (polynomial smin)
      if (k > 0) { const h = clamp(0.5 + 0.5 * (b - a) / k, 0, 1); F[n] = lerp(b, a, h) - k * h * (1 - h); }
      else F[n] = Math.min(a, b);
    } else F[n] = Math.max(a, -b); // subtract
  }
}

// ---------------------------------------------------------------- geometry of the frame
const R0 = 176, KR = Math.exp(Math.PI / 8), R1 = R0 * KR, R2 = R1 * KR;
const pol = (r, deg) => [r * Math.cos(rad(deg)), -r * Math.sin(rad(deg))];
const spiral = (m, sg, t0, t1, n = 16) => Array.from({ length: n + 1 }, (_, i) => { const t = t0 + (t1 - t0) * i / n; return pol(R0 * Math.exp(t), m * 45 + sg * t * 180 / Math.PI); });
const T8 = Math.PI / 8, T4 = Math.PI / 4;
const members = [], nodes = {};
const node = (id, x, y, r, kind) => { nodes[id] = { id, x, y, r, kind, dirs: [] }; };
for (let m = 0; m < 8; m++) node('H' + m, ...pol(R0, m * 45), 12, 'boss');
node('FR', ...pol(R1, 22.5), 40, 'tyre'); node('FL', ...pol(R1, 157.5), 40, 'tyre');
node('RL', ...pol(R1, 202.5), 40, 'tyre'); node('RR', ...pol(R1, 337.5), 40, 'tyre');
node('TF1', ...pol(R1, 67.5), 17, 'foot'); node('TF2', ...pol(R1, 112.5), 17, 'foot');
node('SPD', -R2 - 4, 0, 0, 'hexn'); node('TIL', R2 + 4, 0, 0, 'hexn');
node('BFL', -505, -250, 18, 'foot'); node('BFR', 505, -250, 18, 'foot');
node('PADL', -470, 196, 14, 'pad'); node('PADR', 470, 196, 14, 'pad');
node('BL', -150, 200, 16, 'foot'); node('BR', 150, 200, 16, 'foot');
function link(a, b, pts, ra, rb) {
  const A = nodes[a], B = nodes[b]; pts = pts.map(p => p.slice()); pts[0] = [A.x, A.y]; pts[pts.length - 1] = [B.x, B.y];
  members.push({ a, b, pts, ra, rb });
  const at = (from, step) => { let i = from, d = 0; while (i + step >= 0 && i + step < pts.length && d < 46) { d = Math.hypot(pts[i + step][0] - pts[from][0], pts[i + step][1] - pts[from][1]); i += step; } return Math.atan2(pts[i][1] - pts[from][1], pts[i][0] - pts[from][0]); };
  A.dirs.push(at(0, 1)); B.dirs.push(at(pts.length - 1, -1));
}
const sp = (a, b, m, sg, t0, t1) => link(a, b, spiral(m, sg, t0, t1), t0 ? 8 : 9, t0 ? 7 : 8);
sp('H1', 'TF1', 1, 1, 0, T8); sp('H2', 'TF1', 2, -1, 0, T8); sp('H2', 'TF2', 2, 1, 0, T8); sp('H3', 'TF2', 3, -1, 0, T8);
sp('H0', 'FR', 0, 1, 0, T8); sp('H1', 'FR', 1, -1, 0, T8); sp('H3', 'FL', 3, 1, 0, T8); sp('H4', 'FL', 4, -1, 0, T8);
sp('H4', 'RL', 4, 1, 0, T8); sp('H5', 'RL', 5, -1, 0, T8); sp('H7', 'RR', 7, 1, 0, T8); sp('H0', 'RR', 0, -1, 0, T8);
sp('FR', 'TIL', 1, -1, T8, T4); sp('RR', 'TIL', 7, 1, T8, T4); sp('FL', 'SPD', 3, 1, T8, T4); sp('RL', 'SPD', 5, -1, T8, T4);
const chord = (a, b, ra = 8, rb = 7) => link(a, b, [[nodes[a].x, nodes[a].y], [nodes[b].x, nodes[b].y]], ra, rb);
chord('H5', 'BL'); chord('H6', 'BL'); chord('H6', 'BR'); chord('H7', 'BR');
chord('BL', 'PADL'); chord('BR', 'PADR'); chord('BL', 'BR', 6, 6); chord('RL', 'PADL'); chord('RR', 'PADR');
chord('SPD', 'BFL', 9, 10); chord('TIL', 'BFR', 9, 10); chord('TF1', 'BFR', 6, 6); chord('TF2', 'BFL', 6, 6);

// beam windows: a Warren truss. Ten openings, alternately narrow-top and narrow-bottom.
const sag = x => 6 * (1 - (x / 600) ** 2);
const WIN = Array.from({ length: 10 }, (_, i) => {
  const cx = -468 + i * 104, cy = -278 - sag(cx), up = i % 2 === 0, a = up ? 26 : 56, b = up ? 56 : 26;
  return { cx, cy, pts: [[cx - a, cy - 19], [cx + a, cy - 19], [cx + b, cy + 19], [cx - b, cy + 19]] };
});
const WR = 7; // corner rounding of a window
const winFn = w => { const inset = w.pts.map(([x, y]) => { const dx = x - w.cx, dy = y - w.cy; return [w.cx + dx - Math.sign(dx) * WR, w.cy + dy - Math.sign(dy) * WR]; }); const f = sdPoly(inset); return (x, y) => f(x, y) - WR; };

function build(zen) {
  const F = field();
  // beam: lens of two shallow arcs
  const top = [], bot = [];
  for (let i = 0; i <= 24; i++) { const x = -592 + i * 1184 / 24; top.push([x, -309 - sag(x)]); bot.unshift([x, -247 - sag(x)]); }
  const beam = [...top, ...bot];
  stamp(F, (x, y) => sdPoly(beam)(x, y) - 3, bbox(beam, 24), 'u');
  // gear hub: a turned ring the spirals spring from
  const ring = (x, y) => Math.abs(Math.hypot(x, y) - 170) - 13;
  stamp(F, ring, [-205, -205, 205, 205], 'u', 10);
  if (zen) return F;
  // each member is one body (hard union of its segments), then smooth-unioned into the frame, so it has no beads
  for (const m of members) {
    // waisted members: fuller at both ends, like a printed bone
    const rr = t => lerp(m.ra, m.rb, t) * (1 + 0.45 * Math.pow(Math.abs(2 * t - 1), 4));
    let P = m.pts;
    if (P.length === 2) P = Array.from({ length: 15 }, (_, s) => [lerp(P[0][0], P[1][0], s / 14), lerp(P[0][1], P[1][1], s / 14)]);
    const n = P.length - 1, segs = [];
    for (let i = 0; i < n; i++) segs.push(sdSeg(...P[i], ...P[i + 1], rr(i / n), rr((i + 1) / n)));
    stamp(F, (x, y) => { let d = 1e9; for (const g of segs) d = Math.min(d, g(x, y)); return d; }, bbox(P, 40), 'u', 9);
  }
  // node bodies, then the bone bridges that web neighbouring members (the openings between are the lightening windows)
  for (const n of Object.values(nodes)) {
    if (n.r) stamp(F, sdCircle(n.x, n.y, n.r), [n.x - n.r - 30, n.y - n.r - 30, n.x + n.r + 30, n.y + n.r + 30], 'u', 16);
    const d = [...n.dirs].sort((p, q) => p - q);
    if (n.kind === 'hexn' || n.kind === 'boss') continue;
    for (let i = 0; i < d.length; i++) {
      let gap = d[(i + 1) % d.length] - d[i]; if (gap <= 0) gap += 2 * Math.PI;
      if (gap < 0.45 || gap > 2.4) continue;
      const L = n.r + (n.kind === 'tyre' ? 26 : 22);
      const p = [n.x + Math.cos(d[i]) * L, n.y + Math.sin(d[i]) * L], q = [n.x + Math.cos(d[i] + gap) * L, n.y + Math.sin(d[i] + gap) * L];
      const mid = [n.x + Math.cos(d[i] + gap / 2) * L * 0.78, n.y + Math.sin(d[i] + gap / 2) * L * 0.78];
      stamp(F, sdSeg(...p, ...mid, 5.5, 3.6), bbox([p, mid], 30), 'u', 8);
      stamp(F, sdSeg(...mid, ...q, 3.6, 5.5), bbox([mid, q], 30), 'u', 8);
    }
  }
  // the two module frames: machined hexagons that grow out of the members
  for (const id of ['SPD', 'TIL']) {
    const n = nodes[id], o = sdPoly(hex(n.x, 0, 144));
    stamp(F, (x, y) => Math.abs(o(x, y) + 10) - 8, [n.x - 170, -150, n.x + 170, 150], 'u', 14);
    for (const [hx, hy] of hex(n.x, 0, 134)) stamp(F, sdCircle(hx, hy, 14), [hx - 30, hy - 30, hx + 30, hy + 30], 'u', 10);
    stamp(F, sdPoly(hex(n.x, 0, 125)), [n.x - 130, -130, n.x + 130, 130], 's');
  }
  // lamp bosses and mount pads
  for (const [x, y] of LAMPS) stamp(F, (px, py) => sdSeg(x - 30, y, x + 30, y, 18)(px, py), [x - 62, y - 30, x + 62, y + 30], 'u', 8);
  for (const s of [-1, 1]) stamp(F, sdSeg(s * 470 - 94, 196, s * 470 + 94, 196, 30), [s * 470 - 140, 140, s * 470 + 140, 240], 'u', 14);
  // the gear sits in clear black
  stamp(F, sdCircle(0, 0, 157), [-160, -160, 160, 160], 's');
  return F;
}
const LAMPS = [[-285, 201], [-78, 201], [78, 201], [285, 201]];
const TYRES = ['FL', 'FR', 'RL', 'RR'];

// flat machined faces, bolts and lathe rings, drawn into the height field on top of the print
const SPOT = [], BOLT = [];
for (const id of TYRES) SPOT.push([nodes[id].x, nodes[id].y, 34]);
for (let m = 0; m < 8; m++) if (m !== 2) BOLT.push([...pol(170, m * 45 + 0), 6]);
const STROBE = pol(R0, 90);           // the one strobing part (RL13): a 32 px lens in the top hub boss
SPOT.push([STROBE[0], STROBE[1], 16]);
for (const id of ['TF1', 'TF2', 'BFL', 'BFR', 'BL', 'BR']) { SPOT.push([nodes[id].x, nodes[id].y, 11]); BOLT.push([nodes[id].x, nodes[id].y, 6]); }
for (const s of [-1, 1]) for (const dx of [-104, 104]) { SPOT.push([s * 470 + dx, 196, 13]); BOLT.push([s * 470 + dx, 196, 7]); }
for (const x of [-560, 560]) { SPOT.push([x, -278, 17]); BOLT.push([x, -278, 8]); }
for (const id of ['SPD', 'TIL']) for (const [hx, hy] of hex(nodes[id].x, 0, 134)) BOLT.push([hx, hy, 5]);

// ---------------------------------------------------------------- shading
let seed = 7; const rnd = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
const NOISE = Float32Array.from({ length: 512 * 512 }, rnd);
const noise = (x, y) => NOISE[((y & 511) << 9) | (x & 511)];

function shade(st) {
  const F = build(st.zen), Hf = new Float32Array(WW * HH), flat = new Uint8Array(WW * HH);
  const BEV = 10;
  for (let n = 0; n < F.length; n++) { const t = -F[n]; if (t > 0) Hf[n] = t < BEV ? Math.sqrt(BEV * BEV - (BEV - t) ** 2) : BEV; }
  // members are round, not slabs: blur the height once so ridges are soft
  const blur = (src, r) => { const tmp = new Float32Array(WW * HH), out = new Float32Array(WW * HH);
    for (let y = 0; y < HH; y++) { let s = 0; for (let x = -r; x < WW; x++) { if (x + r < WW) s += src[y * WW + x + r]; if (x - r - 1 >= 0) s -= src[y * WW + x - r - 1]; if (x >= 0) tmp[y * WW + x] = s / (2 * r + 1); } }
    for (let x = 0; x < WW; x++) { let s = 0; for (let y = -r; y < HH; y++) { if (y + r < HH) s += tmp[(y + r) * WW + x]; if (y - r - 1 >= 0) s -= tmp[(y - r - 1) * WW + x]; if (y >= 0) out[y * WW + x] = s / (2 * r + 1); } }
    return out; };
  let hb = blur(Hf, 3); const ao = blur(Hf, 18);
  if (!st.zen) {
    for (const [cx, cy, r] of SPOT) each(cx, cy, r + 2, (n, d) => { if (F[n] < -1 && d < r) { flat[n] = 1; hb[n] = BEV - 3 + clamp(r - d, 0, 1.5) * 0.4; } else if (F[n] < -1 && d < r + 2) hb[n] = BEV - 5; });
    for (const [cx, cy, r] of BOLT) {
      const h = sdPoly(hex(cx, cy, r));
      each(cx, cy, r + 5, (n, d, x, y) => { if (F[n] > -0.5) return; const s = h(x, y);
        if (s < 0) { flat[n] = 2; hb[n] = BEV + 3 + clamp(-s, 0, 2) * 1.2; if (d < r * 0.42) hb[n] -= 3; } else if (d < r + 4) { flat[n] = 1; hb[n] = BEV - 1; } else if (d < r + 5) hb[n] = BEV - 5; });
    }
  }
  function each(cx, cy, r, fn) {
    for (let j = Math.max(0, Math.floor((cy - r - Y0) * SS)); j <= Math.min(HH - 1, Math.ceil((cy + r - Y0) * SS)); j++)
      for (let i = Math.max(0, Math.floor((cx - r - X0) * SS)); i <= Math.min(WW - 1, Math.ceil((cx + r - X0) * SS)); i++) {
        const x = X0 + (i + 0.5) / SS, y = Y0 + (j + 0.5) / SS; fn(j * WW + i, Math.hypot(x - cx, y - cy), x, y); }
  }
  // bond lines where a member meets its node
  const bonds = [];
  if (!st.zen) for (const m of members) { const P = m.pts; for (const end of [0, 1]) { const A = nodes[end ? m.b : m.a]; if (A.kind === 'hexn' || A.kind === 'boss') continue;
    const seq = end ? [...P].reverse() : P; let acc = 0, want = A.r + 40;
    for (let i = 0; i < seq.length - 1; i++) { const [ax, ay] = seq[i], [bx, by] = seq[i + 1], L = Math.hypot(bx - ax, by - ay);
      if (acc + L >= want) { const t = (want - acc) / L, x = lerp(ax, bx, t), y = lerp(ay, by, t), ux = (bx - ax) / L, uy = (by - ay) / L; bonds.push([x, y, ux, uy, Math.max(m.ra, m.rb) + 2]); break; } acc += L; } } }
  for (const [x, y, ux, uy, w] of bonds) each(x, y, w + 4, (n, d, px, py) => { const along = (px - x) * ux + (py - y) * uy, across = Math.abs(-(px - x) * uy + (py - y) * ux);
    if (across < w && F[n] < 0) { if (Math.abs(along) < 1) hb[n] -= 2.6; else if (along > 1 && along < 7) hb[n] += 0.9; } });

  const az = rad(-118 + 25 * clamp(st.gLat, -1.5, 1.5) + 6 * st.gLong), el = rad(38);
  const L = [Math.cos(az) * Math.cos(el), Math.sin(az) * Math.cos(el), Math.sin(el)];
  const H2 = (() => { const v = [L[0], L[1], L[2] + 1], l = Math.hypot(...v); return v.map(c => c / l); })();
  const L2 = [-L[0] * 0.9, -L[1] * 0.9, 0.45];
  const rgb = new Float32Array(WW * HH * 3), alpha = new Float32Array(WW * HH);
  const wins = WIN.map(w => winFn(w));
  const shiftC = [178, 124, 255], primC = [224, 184, 122];
  for (let j = 0; j < HH; j++) for (let i = 0; i < WW; i++) {
    const n = j * WW + i, x = X0 + (i + 0.5) / SS, y = Y0 + (j + 0.5) / SS;
    let c = [0, 0, 0], a = 0;
    if (F[n] < 0.5) {
      a = clamp(0.5 - F[n] * SS, 0, 1);
      const gx = (hb[n + (i < WW - 1 ? 1 : 0)] - hb[n - (i > 0 ? 1 : 0)]) * SS * 0.5, gy = (hb[n + (j < HH - 1 ? WW : 0)] - hb[n - (j > 0 ? WW : 0)]) * SS * 0.5;
      const l = Math.hypot(gx, gy, 1), N = [-gx / l, -gy / l, 1 / l];
      const dif = Math.max(0, N[0] * L[0] + N[1] * L[1] + N[2] * L[2]);
      const fill = Math.max(0, N[0] * L2[0] + N[1] * L2[1] + N[2] * L2[2]);
      const nh = Math.max(0, N[0] * H2[0] + N[1] * H2[1] + N[2] * H2[2]);
      const isBeam = y < -236 - sag(x) && Math.abs(x) < 596 && y > -316;
      // satin bead-blast metal: broad lobe; spot faces and bolts are turned, tighter and brighter
      const f = flat[n];
      const spec = f === 2 ? Math.pow(nh, 40) * 120 : f === 1 ? Math.pow(nh, 18) * 34 : Math.pow(nh, 14) * 62;
      let base = f === 2 ? 62 : f === 1 ? 50 : 46;
      const occ = clamp(1 - Math.max(0, ao[n] - hb[n]) * 0.09, 0.5, 1);
      let v = base * (0.32 + 0.9 * dif) * occ + spec + fill * 22;
      // large soft environment band so long members are not one flat value
      v *= 0.9 + 0.2 * Math.sin((x * L[0] + y * L[1]) / 95);
      const grain = (noise(i, j) - 0.5) * (f ? 5 : 11) + (noise(i >> 2, j >> 2) - 0.5) * 6;
      const layer = f || isBeam ? 0 : Math.sin(y * 2.1) * 1.1;       // print layer lines
      v += grain + layer;
      if (isBeam) v += Math.sin((y + sag(x)) * 7.3) * 0.8 + (noise(i >> 5, j) - 0.5) * 7; // brushed along its length
      if (f === 1) { const near = SPOT.find(s => Math.hypot(x - s[0], y - s[1]) < s[2]); if (near) v += Math.sin(Math.hypot(x - near[0], y - near[1]) * 2.4) * 3.2; }
      v = v > 112 ? 112 + (v - 112) * 0.35 : v;                       // soft knee: structure stays under data
      c = [v * 0.96, v * 0.99, v * 1.05];
      if (st.zen && !isBeam) c = c.map(q => q * 0.6);
    }
    // beam windows: recessed smoked lens, lit from inside, spilling onto the casting
    for (let k = 0; k < 10; k++) {
      const w = WIN[k]; if (Math.abs(x - w.cx) > 82 || Math.abs(y - w.cy) > 44) continue;
      const d = wins[k](x, y), rank = Math.min(k, 9 - k), on = st.win ? st.win[rank] : 0;
      const col = st.shifted ? shiftC : primC;
      if (d < 0) {
        const core = Math.max(0, 1 - ((x - w.cx) / 46) ** 2 * 0.55 - ((y - w.cy) / 21) ** 2 * 0.6);
        if (on) c = col.map(q => q * (0.55 + 0.45 * core) + 40 * core ** 4);
        else { const lip = clamp(1 - (-d) / 5, 0, 1), up = y < w.cy ? 0.35 : 1; c = [12, 13, 16].map(q => q + lip * 34 * up); }
        a = 1;
      } else if (d < 3) { const t = y < w.cy ? 40 : 96; c = [t * 0.96, t, t * 1.05]; a = 1; }
      else if (on && d < 14 && a > 0) { const g = (1 - (d - 3) / 11) ** 2 * 0.28; c = c.map((q, z) => q + col[z] * g); }
    }
    // limiter: the hub bosses hold a steady shift-colour reflection
    if (st.limiter && a > 0) { const r = Math.hypot(x, y); if (r < 190 && r > 156) { const g = 0.16 * Math.max(0, 1 - Math.abs(r - 165) / 22); c = c.map((q, z) => q + shiftC[z] * g); } }
    // load-path glint: non-emissive white running hub to mount along one spiral family
    if (st.glint && a > 0) for (const path of GLINT) {
      let best = 1e9, s = 0, acc = 0;
      for (let q = 0; q < path.length - 1; q++) { const [ax, ay] = path[q], [bx, by] = path[q + 1], dx = bx - ax, dy = by - ay, ll = Math.hypot(dx, dy), h = clamp(((x - ax) * dx + (y - ay) * dy) / (ll * ll), 0, 1), d = Math.hypot(x - ax - dx * h, y - ay - dy * h); if (d < best) { best = d; s = acc + h * ll; } acc += ll; }
      if (best < 16) { const head = acc * 0.66, t = s - head, I = (t > 0 ? Math.exp(-((t / 16) ** 2)) : Math.exp(-((t / 120) ** 2))) * clamp(1.4 - best / 12, 0, 1); c = c.map(q => lerp(q, 232, 0.72 * I)); }
    }
    rgb[n * 3] = c[0]; rgb[n * 3 + 1] = c[1]; rgb[n * 3 + 2] = c[2]; alpha[n] = a;
  }
  // box downsample, composited on OLED black
  const out = Buffer.alloc(W * H * 3);
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) for (let z = 0; z < 3; z++) {
    let s = 0; for (let v = 0; v < SS; v++) for (let u = 0; u < SS; u++) { const n = (y * SS + v) * WW + x * SS + u; s += rgb[n * 3 + z] * alpha[n]; }
    out[(y * W + x) * 3 + z] = clamp(Math.round(s / (SS * SS)), 0, 255);
  }
  return out;
}
const rl = () => [nodes.RL.x, nodes.RL.y], rr = () => [nodes.RR.x, nodes.RR.y];
const GLINT = [[...spiral(4, 1, 0, T8), [nodes.PADL.x, nodes.PADL.y]], [...spiral(0, -1, 0, T8), [nodes.PADR.x, nodes.PADR.y]]];

// ---------------------------------------------------------------- PNG
const CRC = Array.from({ length: 256 }, (_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; });
const crc = b => { let c = 0xffffffff; for (const x of b) c = CRC[(c ^ x) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
const chunk = (t, d) => { const len = Buffer.alloc(4); len.writeUInt32BE(d.length); const body = Buffer.concat([Buffer.from(t), d]); const c = Buffer.alloc(4); c.writeUInt32BE(crc(body)); return Buffer.concat([len, body, c]); };
function png(rgb, w, h) { const raw = Buffer.alloc((w * 3 + 1) * h); for (let y = 0; y < h; y++) rgb.copy(raw, y * (w * 3 + 1) + 1, y * w * 3, (y + 1) * w * 3);
  const ih = Buffer.alloc(13); ih.writeUInt32BE(w, 0); ih.writeUInt32BE(h, 4); ih[8] = 8; ih[9] = 2;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ih), chunk('IDAT', zlib.deflateSync(raw, { level: 6 })), chunk('IEND', Buffer.alloc(0))]); }

// ---------------------------------------------------------------- type, lamps and readouts
// the car's brand mark (Porsche for 3667), recoloured to the zone's ink
const LOGO = Buffer.from(fs.readFileSync(process.env.FH6_LOGO, 'utf8').replace(/fill="#[0-9a-fA-F]{3,6}"/g, 'fill="#B4BAC2"').replace(/<svg /, '<svg fill="#B4BAC2" ')).toString('base64');
const C = { ink: '#F2F4F6', label: '#B4BAC2', dim: '#6E737A', shift: '#B27CFF', warn: '#E0262B', prim: '#D3AE7A' };
const T = (s, x, y, size, o = {}) => `<text x="${x}" y="${y}" font-family="${o.f || 'Saira SemiCondensed'}" font-weight="${o.w || 600}" font-size="${size}" fill="${o.c || C.ink}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}">${s}</text>`;
const COND = 'Saira Condensed', CAPH = 0.688;
// Text by its cap height and cap middle, tracking in em. The optical shift takes back the last letter's tracking.
const M = (s, x, mid, cap, o = {}) => T(s, x + (o.tr || 0) * cap / CAPH / 2, (mid + cap / 2).toFixed(2), (cap / CAPH).toFixed(2), { ...o, ls: ((o.tr || 0) * cap / CAPH).toFixed(2) });
// Figures: every digit in a cell as wide as the face's widest one (0.487 em), the rest at its own width.
import { font } from './glyphs.mjs';
const FIG = font(process.env.FH6_FONTS + '/saira-condensed/SairaCondensed-Bold.ttf');
const F = (text, x, mid, cap, o = {}) => { const em = cap / CAPH, adv = [...text].map((ch) => (/\d/.test(ch) ? 0.487 * em : FIG.curve(ch).adv * cap)); let pen = x - adv.reduce((a, b) => a + b, 0) / 2, r = ''; [...text].forEach((ch, i) => { if (ch !== ' ') r += T(ch, (pen + adv[i] / 2).toFixed(2), (mid + cap / 2).toFixed(2), em.toFixed(2), { f: COND, w: 700, ...o }); pen += adv[i]; }); return r; };
// Static print: every label, name and unit (Lead · Design: at most 0.20 luminance, about 2.5:1 at 960x540). One ink, one heavy face.
const PRINT = '#767B83', LAB = (t, x, mid, cap, o = {}) => M(t, x, mid, cap, { c: PRINT, w: 900, tr: 0.06, ...o });
function overlay(st) {
  let s = '';
  const P = pts => pts.map(p => p.map(v => v.toFixed(1)).join(',')).join(' ');
  // lens end arcs
  for (const g of [-1, 1]) s += `<path d="M${g * 610} -306 A44 44 0 0 ${g > 0 ? 1 : 0} ${g * 610} -240" fill="none" stroke="#767B83" stroke-opacity="1" stroke-width="2" stroke-linecap="round"/>`;
  // gear in the double hexagon window
  const lit = st.shifted;
  s += `<polygon points="${P(hex(0, 0, 150))}" fill="none" stroke="${lit ? C.shift : '#747980'}" stroke-width="${lit ? 4 : 2}" stroke-linejoin="round"/><polygon points="${P(hex(0, 0, 142))}" fill="none" stroke="${lit ? C.shift : '#4A4F57'}" stroke-width="1.5" stroke-linejoin="round"/>`;
  // R and N fill the corners of their box, two digits its width: both are set smaller than one digit.
  // N rests at 72 % ink and R wears the warning colour, as the shared gear glyph draws them.
  s += M(st.gear, 0, 0, st.gear.length > 1 ? 168 : /\d/.test(st.gear) ? 232 : 212, { f: COND, w: 800, c: st.gear === 'R' ? C.warn : C.ink, op: st.gear === 'N' ? 0.72 : 1 });
  if (st.zen) return s;
  const sx = nodes.SPD.x, tx = nodes.TIL.x;
  s += F(st.speed, sx, -4, 88) + LAB('MPH', sx, 64, 16);
  st.tiles.forEach(([k, v], i) => { const y = -76 + i * 66; s += LAB(k, tx, y, 15) + F(v, tx, y + 28, 27); if (i) s += `<line x1="${tx - 58}" y1="${y - 14}" x2="${tx + 58}" y2="${y - 14}" stroke="#2A2E35" stroke-width="1.5"/>`; });
  TYRES.forEach((id, i) => { const n = nodes[id], slip = st.slip[i];
    // The socket's floor. Two arcs in its groove light gold when the tyre is hot and, half as thick again,
    // white as it nears the grip limit; past the limit they close to a red ring. No light above or below the figure.
    s += `<circle cx="${n.x}" cy="${n.y}" r="31" fill="#050506"/>`;
    if (slip > 1) s += `<circle cx="${n.x}" cy="${n.y}" r="33.2" fill="none" stroke="${C.warn}" stroke-width="3"/>`;
    else if (slip > 0.8 || st.hot[i]) for (const g of [-1, 1]) { const q = 50 * Math.PI / 180, X = (n.x + g * 33.2 * Math.cos(q)).toFixed(2), Y = 33.2 * Math.sin(q);
      s += `<path d="M${X} ${(n.y - Y).toFixed(2)} A33.2 33.2 0 0 ${g > 0 ? 1 : 0} ${X} ${(n.y + Y).toFixed(2)}" fill="none" stroke="${slip > 0.8 ? C.ink : C.prim}" stroke-width="${slip > 0.8 ? 3 : 2}" stroke-linecap="round"/>`; }
    s += F(st.tyre[i], n.x, n.y, 22, { w: 800 }); });
  ['SPIN', 'FUEL', 'LIM', 'LOCK'].forEach((name, i) => { const [x, y] = LAMPS[i], on = st.lamps.includes(name), col = name === 'LIM' ? C.shift : name === 'FUEL' ? C.warn : C.prim;
    s += `<rect x="${x - 42}" y="${y - 15}" width="84" height="30" rx="15" fill="${on ? col : '#0B0C0E'}"/>` + LAB(name, x, y, 15, { c: on ? '#000' : PRINT });
    if (name === 'SPIN' || name === 'LOCK') s += LAB('MODEL', x, y + 31, 14); });
  // the printed plates: black anodised inserts in the pads, dark enough for the print
  for (const x of [-550, 390]) s += `<rect x="${x}" y="173" width="160" height="46" rx="8" fill="#0E0F10" stroke="#30343B" stroke-width="1.5"/>`;
  s += LAB('PI 900 · AWD', -470, 196, 17, { tr: 0 });
  // logo zone: 56 px square on the right mount pad; the car's brand (Porsche for 3667) or the driver's name
  if (st.logo === 'name') s += M('TJX', 470, 196, 18, { c: '#B4BAC2', tr: 0.16, w: 700 });
  else s += `<image x="398" y="178" width="144" height="36" href="data:image/svg+xml;base64,${LOGO}"/>`;
  // the limiter strobe: one 32 px lens in the top hub boss, white-hot on (no red), dark off
  { const [x, y] = STROBE; s += `<circle cx="${x}" cy="${y}" r="12" fill="#0B0C0E"/>`;
    if (st.strobe) s += `<defs><radialGradient id="hot"><stop offset="0" stop-color="#FFFFFF"/><stop offset="0.45" stop-color="#FFE8EC"/><stop offset="1" stop-color="#FFE8EC" stop-opacity="0"/></radialGradient></defs><circle cx="${x}" cy="${y}" r="16" fill="url(#hot)"/><circle cx="${x}" cy="${y}" r="9" fill="#FFF6F7"/>`; }

  return s;
}

// ---------------------------------------------------------------- states
const base = { gLat: 0, gLong: 0, gear: '4', speed: '84', tyre: ['165', '169', '176', '178'], hot: [0, 0, 0, 0], slip: [0, 0, 0, 0], lamps: [], win: [0, 0, 0, 0, 0],
  tiles: [['POWER', '412 hp'], ['BOOST', '13.1 psi'], ['TRIP', '18.1 mi']] };
const states = {
  '01_idle': { ...base, gear: 'N', speed: '0', tyre: ['75', '75', '75', '75'], tiles: [['POWER', '18 hp'], ['BOOST', '0.0 psi'], ['TRIP', '0.0 mi']] },
  '02_build_up': { ...base, gLat: 1.0, win: [1, 1, 0, 0, 0], tyre: ['198', '219', '205', '226'], hot: [0, 1, 0, 1] },
  '03_shift': { ...base, shifted: true, win: [1, 1, 1, 1, 1], gear: '4', speed: '131', tiles: [['LAP 3', '1:12.4'], ['LAST', '1:48.9'], ['BEST', '1:47.2']] },
  '04_limiter': { ...base, shifted: true, limiter: true, strobe: true, win: [1, 1, 1, 1, 1], gear: '4', speed: '134', lamps: ['LIM'], tiles: [['LAP 3', '1:13.0'], ['LAST', '1:48.9'], ['BEST', '1:47.2']] },
  '04b_limiter_off': { ...base, shifted: true, limiter: true, strobe: false, win: [1, 1, 1, 1, 1], gear: '4', speed: '134', lamps: ['LIM'], tiles: [['LAP 3', '1:13.0'], ['LAST', '1:48.9'], ['BEST', '1:47.2']] },
  '08_logo_name': { ...base, logo: 'name' },
  '05_drift_braking': { ...base, gLat: -1.4, gLong: 0.8, gear: '3', speed: '67', tyre: ['205', '208', '234', '244'], hot: [0, 0, 1, 1], slip: [0, 0, 0.9, 1.2], lamps: ['SPIN'] },
  '06_upshift_glint': { ...base, gLat: 0.3, gear: '5', speed: '118', glint: true },
  '07_zen': { ...base, zen: true },
  // The widest texts the dash can show.
  '09_top_speed': { ...base, shifted: true, win: [1, 1, 1, 1, 1], gear: '10', speed: '268', tyre: ['212', '214', '221', '218'], hot: [1, 1, 1, 1], tiles: [['LAP 128', '12:34.5'], ['LAST', '12:41.8'], ['BEST', '12:28.6']] },
  '10_reverse': { ...base, gear: 'R', speed: '8', tiles: [['POWER', '1999 hp'], ['BOOST', '14.7 psi'], ['TRIP', '1888 mi']] },
};
// The raster structure and the SVG type are composited here: visual-review's render-svg draws no raster
// <image>, so the type is rendered alone on a transparent ground and laid over the structure (premultiplied over).
import { execFileSync } from 'node:child_process';
const VR = process.env.USERPROFILE + '/Documents/Dash_Tools/bin/visual-review.exe';
const FONTS = process.env.FH6_FONTS;
function readPng(file) {
  const b = fs.readFileSync(file); let p = 8, w, h, ct; const idat = [];
  while (p < b.length) { const len = b.readUInt32BE(p), t = b.toString('ascii', p + 4, p + 8), d = b.subarray(p + 8, p + 8 + len);
    if (t === 'IHDR') { w = d.readUInt32BE(0); h = d.readUInt32BE(4); ct = d[9]; if (d[8] !== 8) throw new Error('bit depth ' + d[8]); }
    if (t === 'IDAT') idat.push(d); p += 12 + len; }
  const bpp = { 6: 4, 2: 3, 4: 2, 0: 1 }[ct], raw = zlib.inflateSync(Buffer.concat(idat)), st = w * bpp, out = Buffer.alloc(w * h * bpp);
  for (let y = 0; y < h; y++) { const f = raw[y * (st + 1)], src = y * (st + 1) + 1, o = y * st;
    for (let x = 0; x < st; x++) { const a = x >= bpp ? out[o + x - bpp] : 0, up = y ? out[o - st + x] : 0, c = x >= bpp && y ? out[o - st + x - bpp] : 0; let v = raw[src + x];
      if (f === 1) v += a; else if (f === 2) v += up; else if (f === 3) v += (a + up) >> 1;
      else if (f === 4) { const pp = a + up - c, pa = Math.abs(pp - a), pb = Math.abs(pp - up), pc = Math.abs(pp - c); v += pa <= pb && pa <= pc ? a : pb <= pc ? up : c; }
      out[o + x] = v & 255; } }
  return { w, h, bpp, px: out };
}
const only = process.argv[3];
for (const [name, st] of Object.entries(states)) {
  if (only && !name.startsWith(only)) continue;
  const frame = Buffer.alloc(3840 * 2160 * 3), dash = shade(st);
  for (let y = 0; y < H; y++) dash.copy(frame, ((Y0 + AY + y) * 3840 + X0 + AX) * 3, y * W * 3, (y + 1) * W * 3);
  const ovf = `${OUT}/${name}_overlay`;
  fs.writeFileSync(ovf + '.svg', `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><g transform="translate(${AX} ${AY})">${overlay(st)}</g></svg>`);
  const args = ['render-svg', ovf + '.svg', '--background', 'none', '--out', ovf + '.png']; if (FONTS) args.push('--fonts', FONTS);
  const log = execFileSync(VR, args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }); if (/warn/i.test(log)) console.log(log.trim());
  const o = readPng(ovf + '.png'); if (o.bpp !== 4 || o.w !== 3840) throw new Error('overlay is not a 3840 RGBA PNG');
  for (let i = 0, n = 3840 * 2160; i < n; i++) { const a = o.px[i * 4 + 3]; if (!a) continue;
    for (let z = 0; z < 3; z++) frame[i * 3 + z] = clamp(Math.round(o.px[i * 4 + z] + frame[i * 3 + z] * (1 - a / 255)), 0, 255); }
  fs.writeFileSync(`${OUT}/${name}.png`, png(frame, 3840, 2160));
  console.log(name);
}
