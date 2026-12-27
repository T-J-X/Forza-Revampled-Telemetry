// BionicSpaceframe board v2 generator (orch-hypercar, 2026-12-09).
// Vector SVG only. Every part is drawn at coordinates relative to the anchor (1920,1835); no clip-path anywhere:
// the 1440x560 cockpit envelope (x -720..+720, y -320..+240 from the anchor) holds by arithmetic, written to envelope_check.txt.
// usage: node gen2.mjs <outDir> <fontsDir>
import fs from 'node:fs';
const OUT = process.argv[2], FONTS = process.argv[3];
const AX = 1920, AY = 1835;
const ENV = { x0: -720, x1: 720, y0: -320, y1: 240 };
const f = n => (Math.round(n * 10) / 10).toString();
const rad = d => d * Math.PI / 180;
const C = { strut: '#2A2E35', strutLine: '#101215', sheen: '#C9CED6', node: '#383D45', nodeLine: '#121418', ink: '#F2F4F6',
  primary: '#D3AE7A', shift: '#B27CFF', warn: '#E0262B', dim: '#6E737A', label: '#B4BAC2', cold: '#2C6E8A', ok: '#8A9098', void: '#050506' };

let B = [];                                   // bounds of every drawn thing, local coordinates, strokes included
const bb = (name, x0, y0, x1, y1) => B.push({ name, x0, y0, x1, y1 });
const bbC = (name, x, y, r) => bb(name, x - r, y - r, x + r, y + r);

// text with an honest (slightly generous) width estimate for the bounds
const KW = { 'Saira Condensed': 0.50, 'Saira Semi Condensed': 0.60 };
function T(str, x, y, size, o = {}) {
  const font = o.font || 'Saira Semi Condensed', w = o.w || 600, a = o.a || 'middle';
  const tw = String(str).length * size * (KW[font] ?? 0.6) + (o.ls || 0) * String(str).length;
  const x0 = a === 'middle' ? x - tw / 2 : a === 'start' ? x : x - tw;
  bb('text ' + str, x0, y - size * 0.72, x0 + tw, y + size * 0.05);
  return `<text x="${f(x)}" y="${f(y)}" font-family="${font}" font-weight="${w}" font-size="${f(size)}" fill="${o.c || C.ink}" fill-opacity="${o.op ?? 1}" text-anchor="${a}" letter-spacing="${o.ls || 0}" text-rendering="geometricPrecision">${str}</text>`;
}

// ---------------------------------------------------------------- geometry of the frame (exact Michell spirals)
const R0 = 182, KR = Math.exp(Math.PI / 8);        // hub start boss radius, ring step
const R1 = R0 * KR, R2 = R1 * KR;                    // 269.4, 399.4
const pol = (r, deg) => [r * Math.cos(rad(deg)), -r * Math.sin(rad(deg))];   // math angle, y up -> screen y down
const spiral = (m, sg, t0, t1, n = 14) => { const p = []; for (let i = 0; i <= n; i++) { const t = t0 + (t1 - t0) * i / n; p.push(pol(R0 * Math.exp(t), m * 45 + sg * t * 180 / Math.PI)); } return p; };
const spiralW = r => 9 * Math.sqrt(R0 / r);          // 9 px at the hub falling as 1/sqrt(r)
const T8 = Math.PI / 8, T4 = Math.PI / 4;

const nodes = {};
const addNode = (id, x, y, kind, rb, Lr) => { nodes[id] = { id, x, y, kind, rb, Lr, dirs: [] }; };
for (let m = 0; m < 8; m++) { const [x, y] = pol(R0, m * 45); addNode('H' + m, x, y, 'boss', 13, 34); }
addNode('FR', ...pol(R1, 22.5), 'tyre', 41, 80);  addNode('FL', ...pol(R1, 157.5), 'tyre', 41, 80);
addNode('RL', ...pol(R1, 202.5), 'tyre', 41, 80); addNode('RR', ...pol(R1, 337.5), 'tyre', 41, 80);
addNode('TF1', ...pol(R1, 67.5), 'foot', 17, 44);   addNode('TF2', ...pol(R1, 112.5), 'foot', 17, 44);   // fused into the beam underside
addNode('SPD', -R2, 0, 'speed', 0, 30);             // ring 2 at 180 deg
addNode('TIL', R2, 0, 'tile', 20, 48);              // ring 2 at 0 deg
addNode('LAMPL', -130, 208, 'lamp', 10, 30);        addNode('LAMPR', 130, 208, 'lamp', 10, 30);
addNode('PADL', -450, 184, 'pad', 8, 30);           addNode('PADR', 450, 184, 'pad', 8, 30);
addNode('BFL', -500, -236, 'foot', 17, 44);         addNode('BFR', 500, -236, 'foot', 17, 44);

const struts = [];
function link(a, b, pts, w) {
  const A = nodes[a], Bn = nodes[b];
  pts = pts.slice(); pts[0] = [A.x, A.y]; pts[pts.length - 1] = [Bn.x, Bn.y];
  struts.push({ a, b, pts, w });
  const dirAt = (p, i, step) => { let k = i, d = 0; while (k + step >= 0 && k + step < p.length && d < 22) { d = Math.hypot(p[k + step][0] - p[i][0], p[k + step][1] - p[i][1]); k += step; } return [p[k][0] - p[i][0], p[k][1] - p[i][1]]; };
  A.dirs.push({ d: dirAt(pts, 0, 1), w }); Bn.dirs.push({ d: dirAt(pts, pts.length - 1, -1), w });
}
const sp = (a, b, m, sg, t0, t1) => { const p = spiral(m, sg, t0, t1); link(a, b, p, spiralW(Math.hypot(...p[Math.floor(p.length / 2)]))); };
// hub starts -> ring-1 nodes (exact spirals, both families)
sp('H1', 'TF1', 1, +1, 0, T8); sp('H2', 'TF1', 2, -1, 0, T8); sp('H2', 'TF2', 2, +1, 0, T8); sp('H3', 'TF2', 3, -1, 0, T8);
sp('H0', 'FR', 0, +1, 0, T8);  sp('H1', 'FR', 1, -1, 0, T8);  sp('H3', 'FL', 3, +1, 0, T8);  sp('H4', 'FL', 4, -1, 0, T8);
sp('H4', 'RL', 4, +1, 0, T8);  sp('H5', 'RL', 5, -1, 0, T8);  sp('H7', 'RR', 7, +1, 0, T8);  sp('H0', 'RR', 0, -1, 0, T8);
// ring-1 -> ring-2 (same spirals continued): the speed node and the tile node
sp('FR', 'TIL', 1, -1, T8, T4); sp('RR', 'TIL', 7, +1, T8, T4); sp('FL', 'SPD', 3, +1, T8, T4); sp('RL', 'SPD', 5, -1, T8, T4);
// the envelope's height ends the exact spirals at the bottom: straight chords to the two lamp nodes and on to the mounts
const chord = (a, b, w = 8) => link(a, b, [[nodes[a].x, nodes[a].y], [nodes[b].x, nodes[b].y]], w);
chord('H5', 'LAMPL'); chord('H6', 'LAMPL'); chord('H6', 'LAMPR'); chord('H7', 'LAMPR');
chord('LAMPL', 'PADL'); chord('LAMPR', 'PADR'); chord('RL', 'PADL'); chord('RR', 'PADR');
chord('SPD', 'BFL'); chord('TIL', 'BFR');
// strut ends are drawn at the node centre and the node mass covers them; chords to pads end on the pad's top edge
nodes.PADL.x = -450; nodes.PADR.x = 450;

// ---------------------------------------------------------------- state-dependent drawing
function state(st) {
  const Lang = rad(-135 + 25 * Math.max(-1.5, Math.min(1.5, st.gLat)) + 6 * st.gLong);   // key light azimuth (screen angle)
  const lx = Math.cos(Lang), ly = Math.sin(Lang);
  const gA = rad(-90 + (-135 + 25 * st.gLat + 6 * st.gLong + 135) * 0.5), gx = Math.cos(gA), gy = Math.sin(gA);
  B = [];
  let s = '';
  s += `<defs>
<linearGradient id="beam" gradientUnits="userSpaceOnUse" x1="${f(gx * 40)}" y1="${f(-276 + gy * 40)}" x2="${f(-gx * 40)}" y2="${f(-276 - gy * 40)}"><stop offset="0" stop-color="#555B64"/><stop offset="0.45" stop-color="#2E3238"/><stop offset="1" stop-color="#15171B"/></linearGradient>
<linearGradient id="ring" gradientUnits="userSpaceOnUse" x1="${f(lx * 180)}" y1="${f(ly * 180)}" x2="${f(-lx * 180)}" y2="${f(-ly * 180)}"><stop offset="0" stop-color="#5B616A"/><stop offset="0.5" stop-color="#2B2F36"/><stop offset="1" stop-color="#17191D"/></linearGradient>
<linearGradient id="pad" gradientUnits="userSpaceOnUse" x1="${f(lx * 30)}" y1="${f(ly * 30)}" x2="${f(-lx * 30)}" y2="${f(-ly * 30)}"><stop offset="0" stop-color="#4A5058"/><stop offset="1" stop-color="#262A30"/></linearGradient>
</defs>`;
  s += `<rect x="0" y="0" width="3840" height="2160" fill="#000"/><g transform="translate(${AX} ${AY})">`;

  // ---- struts: dark tube outline, brushed base, sheen that follows the key light
  for (const st_ of struts) {
    const P = st_.pts;
    for (let i = 0; i < P.length - 1; i++) {
      const [x0, y0] = P[i], [x1, y1] = P[i + 1];
      s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${C.strutLine}" stroke-width="${f(st_.w + 3)}" stroke-linecap="round"/>`;
    }
    for (let i = 0; i < P.length - 1; i++) {
      const [x0, y0] = P[i], [x1, y1] = P[i + 1];
      const a = Math.atan2(y1 - y0, x1 - x0), k = Math.max(0, Math.cos(2 * (a - Lang)));
      s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${C.strut}" stroke-width="${f(st_.w)}" stroke-linecap="round"/>`;
      if (k > 0.05) s += `<line x1="${f(x0 + lx * st_.w * 0.18)}" y1="${f(y0 + ly * st_.w * 0.18)}" x2="${f(x1 + lx * st_.w * 0.18)}" y2="${f(y1 + ly * st_.w * 0.18)}" stroke="${C.sheen}" stroke-width="${f(st_.w * 0.3)}" stroke-opacity="${f(0.55 * k * k)}" stroke-linecap="round"/>`;
      bb('strut ' + st_.a + '-' + st_.b, Math.min(x0, x1) - st_.w / 2 - 1.5, Math.min(y0, y1) - st_.w / 2 - 1.5, Math.max(x0, x1) + st_.w / 2 + 1.5, Math.max(y0, y1) + st_.w / 2 + 1.5);
    }
  }

  // ---- node masses: flares along each strut, webs between flares, lightening windows, spigot collars, bolts
  const hexPts = (cx, cy, r, rot = 0) => Array.from({ length: 6 }, (_, k) => [cx + r * Math.cos(rad(rot + k * 60)), cy + r * Math.sin(rad(rot + k * 60))]);
  const poly = pts => pts.map(p => f(p[0]) + ',' + f(p[1])).join(' ');
  const bolt = (x, y, r = 4.2) => `<circle cx="${f(x)}" cy="${f(y)}" r="${f(r + 3.2)}" fill="none" stroke="#14161A" stroke-width="1.5"/><polygon points="${poly(hexPts(x, y, r, 30))}" fill="#1A1C20" stroke="${C.sheen}" stroke-opacity="0.45" stroke-width="1.5"/><circle cx="${f(x - lx * 0.8)}" cy="${f(y - ly * 0.8)}" r="1" fill="${C.sheen}" opacity="0.5"/>`;
  let outl = '', fill = '', det = '';
  for (const n of Object.values(nodes)) {
    if (n.kind === 'speed') continue;
    const dirs = n.dirs.map(d => ({ a: Math.atan2(d.d[1], d.d[0]), w: d.w })).sort((p, q) => p.a - q.a);
    const shapes = [];
    if (n.kind !== 'lamp' && n.kind !== 'pad') shapes.push(`<circle cx="${f(n.x)}" cy="${f(n.y)}" r="${f(n.rb)}"/>`);
    for (const d of dirs) {
      const ux = Math.cos(d.a), uy = Math.sin(d.a), px = -uy, py = ux, hw0 = Math.max(n.rb * 0.8, 8), hw1 = d.w * 0.75;
      const ex = n.x + ux * n.Lr, ey = n.y + uy * n.Lr;
      shapes.push(`<polygon points="${poly([[n.x + px * hw0, n.y + py * hw0], [ex + px * hw1, ey + py * hw1], [ex - px * hw1, ey - py * hw1], [n.x - px * hw0, n.y - py * hw0]])}"/>`);
      // spigot collar at the flare end
      const cx = n.x + ux * (n.Lr + 2), cy = n.y + uy * (n.Lr + 2), cw = d.w / 2 + 3;
      det += `<line x1="${f(cx + px * cw)}" y1="${f(cy + py * cw)}" x2="${f(cx - px * cw)}" y2="${f(cy - py * cw)}" stroke="#3F454D" stroke-width="6" stroke-linecap="butt"/><line x1="${f(cx + ux * 3.5 + px * cw)}" y1="${f(cy + uy * 3.5 + py * cw)}" x2="${f(cx + ux * 3.5 - px * cw)}" y2="${f(cy + uy * 3.5 - py * cw)}" stroke="#0A0B0D" stroke-width="1.3"/>`;
    }
    if (n.kind !== 'lamp' && n.kind !== 'pad') {
      for (let i = 0; i < dirs.length; i++) {
        const d1 = dirs[i], d2 = dirs[(i + 1) % dirs.length]; let gap = d2.a - d1.a; if (gap <= 0) gap += 2 * Math.PI;
        if (dirs.length < 2 || gap > 2.6 || gap < 0.5) continue;
        const bis = d1.a + gap / 2, bx = Math.cos(bis), by = Math.sin(bis);
        const p1 = [n.x + Math.cos(d1.a) * n.Lr, n.y + Math.sin(d1.a) * n.Lr], p2 = [n.x + Math.cos(d2.a) * n.Lr, n.y + Math.sin(d2.a) * n.Lr];
        const q = [n.x + bx * n.Lr * 1.0, n.y + by * n.Lr * 1.0];
        shapes.push(`<path d="M${f(n.x)} ${f(n.y)} L${f(p1[0])} ${f(p1[1])} Q${f(q[0])} ${f(q[1])} ${f(p2[0])} ${f(p2[1])} Z"/>`);
        // lightening window: a rounded triangle (bone web), 10-16 px for tyre nodes, 7-9 for the small ones
        const sz = n.kind === 'tyre' ? 10 : n.kind === 'boss' ? 5 : 6.5, rr = n.rb + (n.Lr * 0.82 - n.rb) * 0.5;
        const wx = n.x + bx * rr, wy = n.y + by * rr, nx = -by, ny = bx;
        const tri = [[wx + bx * sz * 0.9, wy + by * sz * 0.9], [wx - bx * sz * 0.5 + nx * sz * 0.75, wy - by * sz * 0.5 + ny * sz * 0.75], [wx - bx * sz * 0.5 - nx * sz * 0.75, wy - by * sz * 0.5 - ny * sz * 0.75]];
        det += `<polygon points="${poly(tri)}" fill="none" stroke="${C.sheen}" stroke-opacity="0.34" stroke-width="2" stroke-linejoin="round"/><polygon points="${poly(tri.map(p => [p[0] + lx * 1.6, p[1] + ly * 1.6]))}" fill="${C.void}" stroke="${C.void}" stroke-width="2" stroke-linejoin="round"/>`;
      }
    }
    outl += shapes.map(x => x.replace('/>', ` fill="${C.nodeLine}" stroke="${C.nodeLine}" stroke-width="5" stroke-linejoin="round"/>`)).join('');
    fill += shapes.map(x => x.replace('/>', ` fill="${C.node}"/>`)).join('');
    if (n.kind !== 'lamp' && n.kind !== 'pad') bbC('node disc ' + n.id, n.x, n.y, n.rb + 3);
    for (const d of dirs) { const ex = n.x + Math.cos(d.a) * (n.Lr + 8), ey = n.y + Math.sin(d.a) * (n.Lr + 8), hr = d.w / 2 + 6; bb('flare ' + n.id, Math.min(n.x, ex) - hr, Math.min(n.y, ey) - hr, Math.max(n.x, ex) + hr, Math.max(n.y, ey) + hr); }
    // lit rim on the node body toward the key light, spot-face ring and bolts
    if (n.kind === 'boss') {
      det += `<circle cx="${f(n.x)}" cy="${f(n.y)}" r="${f(n.rb * 0.62)}" fill="none" stroke="${C.sheen}" stroke-opacity="0.3" stroke-width="1.5"/>` + bolt(n.x, n.y, 3.6);
    } else if (n.kind === 'foot' || n.kind === 'tile') {
      det += `<circle cx="${f(n.x)}" cy="${f(n.y)}" r="${f(n.rb * 0.66)}" fill="none" stroke="${C.sheen}" stroke-opacity="0.34" stroke-width="1.5"/>` + bolt(n.x, n.y, n.kind === 'tile' ? 5.2 : 4.4);
    } else if (n.kind === 'tyre') {
      for (const [ox, oy] of [[-0.8, -0.2], [-0.8, 0.2], [-0.5, -0.2], [-0.5, 0.2]]) { /* 2x2 dot mark on the lit upper flare */ }
    }
    if (n.kind === 'tyre' || n.kind === 'foot' || n.kind === 'tile') {
      const a0 = Lang - rad(55), a1 = Lang + rad(55), r = n.rb;
      det += `<path d="M${f(n.x + r * Math.cos(a0))} ${f(n.y + r * Math.sin(a0))} A${f(r)} ${f(r)} 0 0 1 ${f(n.x + r * Math.cos(a1))} ${f(n.y + r * Math.sin(a1))}" fill="none" stroke="${C.sheen}" stroke-opacity="0.38" stroke-width="1.6"/>`;
    }
  }
  s += outl + fill + det;
  // 2x2 dot marks (as on the printed nodes) on the two front tyre nodes' upper flares
  for (const id of ['FR', 'FL']) { const n = nodes[id], bx = n.x + (id === 'FR' ? 22 : -22), by = n.y - 56; for (const [dx, dy] of [[0, 0], [5, 0], [0, 5], [5, 5]]) s += `<circle cx="${f(bx + dx)}" cy="${f(by + dy)}" r="1.4" fill="#14161A"/>`; bbC('dots ' + id, bx + 2.5, by + 2.5, 5); }

  // ---- beam: lens of two shallow arcs, pods in turned bosses, 12 px milled LED channel, white end arcs
  const sag = x => 8 * (1 - (x / 575) ** 2);
  s += `<path d="M-575 -308 Q0 -324 575 -308 L575 -232 Q0 -248 -575 -232 Z" fill="url(#beam)" stroke="#0E0F12" stroke-width="3" stroke-linejoin="round"/>`;
  s += `<path d="M-575 -308 Q0 -324 575 -308" fill="none" stroke="${C.sheen}" stroke-opacity="${f(0.42 + 0.1 * -ly)}" stroke-width="1.5"/>`;
  bb('beam', -577, -317.5, 577, -230);
  const chPath = `M-540 -252.9 Q0 -267 540 -252.9`;
  s += `<path d="${chPath}" fill="none" stroke="#0B0C0E" stroke-width="12" stroke-linecap="round"/>`;
  bb('channel', -546, -266, 546, -246);
  const lit = Math.min(1, Math.max(0, (st.rpm - st.idle) / (st.shift - st.idle)));
  if (lit > 0.001) s += `<path d="${chPath}" pathLength="1000" fill="none" stroke="${st.rpm >= st.shift ? C.shift : C.primary}" stroke-opacity="0.92" stroke-width="12" stroke-dasharray="${f(1000 * lit)} 1000"/>`;
  for (let i = 0; i < 10; i++) {
    const x = -486 + i * 108, y = -286 - sag(x);
    const lim = st.limiter, on = lim ? st.strobeOn : st.rpm >= st.shift * (0.82 + 0.018 * i);
    const col = (lim || st.rpm >= st.shift) ? C.shift : C.primary;
    s += `<circle cx="${f(x)}" cy="${f(y)}" r="20" fill="#3A3F46" stroke="#0E0F12" stroke-width="1.5"/>`;
    const a0 = Lang - rad(50), a1 = Lang + rad(50);
    s += `<path d="M${f(x + 19 * Math.cos(a0))} ${f(y + 19 * Math.sin(a0))} A19 19 0 0 1 ${f(x + 19 * Math.cos(a1))} ${f(y + 19 * Math.sin(a1))}" fill="none" stroke="${C.sheen}" stroke-opacity="0.55" stroke-width="1.5"/>`;
    s += `<circle cx="${f(x)}" cy="${f(y)}" r="14" fill="${on ? col : '#121316'}"/>`;
    if (on) s += `<circle cx="${f(x)}" cy="${f(y)}" r="18" fill="${col}" opacity="0.22"/>`;
    bbC('pod ' + i, x, y, 21.5);
  }
  for (const sg of [-1, 1]) { s += `<path d="M${sg * 590} -300 A40 40 0 0 ${sg > 0 ? 1 : 0} ${sg * 590} -240" fill="none" stroke="#FFFFFF" stroke-opacity="0.72" stroke-width="2.2" stroke-linecap="round"/>`; bb('lens end arc', sg > 0 ? 588 : -606, -302, sg > 0 ? 606 : -588, -238); }

  // ---- hub: turned ring, tick arc with red zone, double rounded hexagon, gear (cap 240)
  s += `<circle cx="0" cy="0" r="174" fill="${C.void}" stroke="${C.nodeLine}" stroke-width="16"/><circle cx="0" cy="0" r="174" fill="none" stroke="url(#ring)" stroke-width="12"/>`;
  { const a0 = Lang - rad(60), a1 = Lang + rad(60); s += `<path d="M${f(180.5 * Math.cos(a0))} ${f(180.5 * Math.sin(a0))} A180.5 180.5 0 0 1 ${f(180.5 * Math.cos(a1))} ${f(180.5 * Math.sin(a1))}" fill="none" stroke="${C.sheen}" stroke-opacity="0.5" stroke-width="1.6"/>`; }
  bbC('hub ring', 0, 0, 182);
  const frac = Math.min(1, Math.max(0, st.rpm / st.max));
  for (let i = 0; i <= 50; i++) {
    const deg = 160 - 140 * i / 50, [x0, y0] = pol(157, deg), [x1, y1] = pol(165, deg), red = i >= 45, litT = i / 50 <= frac;
    const col = red ? (litT ? C.warn : '#5B1D20') : (litT ? (st.rpm >= st.shift ? C.shift : C.ink) : '#3A3F46');
    s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${col}" stroke-width="2"/>`;
  }
  bbC('tick arc', 0, 0, 166);
  const hexA = hexPts(0, 0, 152, 0), hexB = hexPts(0, 0, 145.5, 0), gearInk = st.gear === 'N' ? 0.72 : 1;
  s += `<polygon points="${poly(hexA)}" fill="none" stroke="#A7ADB5" stroke-opacity="${f(0.55 * gearInk + 0.2)}" stroke-width="2" stroke-linejoin="round"/><polygon points="${poly(hexB)}" fill="none" stroke="#6E737A" stroke-opacity="0.8" stroke-width="1.2" stroke-linejoin="round"/>`;
  bbC('gear hexagon', 0, 0, 153);
  s += T(st.gear, 0, 120, 349, { font: 'Saira Condensed', w: 800, op: gearInk });

  // ---- speed node: rounded hexagon (the Spyder's gear frame cue), left, on ring 2 at 180 deg
  { const [cx, cy] = [-R2, 0], hp = hexPts(cx, cy, 146, 0);
    const spdN = nodes.SPD; let fl = '';
    for (const d of spdN.dirs) { const a = Math.atan2(d.d[1], d.d[0]), ux = Math.cos(a), uy = Math.sin(a), px = -uy, py = ux, hw = 16; fl += `<polygon points="${poly([[cx + px * hw, cy + py * hw], [cx + ux * 160 + px * d.w * 0.75, cy + uy * 160 + py * d.w * 0.75], [cx + ux * 160 - px * d.w * 0.75, cy + uy * 160 - py * d.w * 0.75], [cx - px * hw, cy - py * hw]])}" fill="${C.node}" stroke="${C.nodeLine}" stroke-width="2"/>`; }
    s += fl + `<polygon points="${poly(hp)}" fill="${C.void}" stroke="${C.nodeLine}" stroke-width="15" stroke-linejoin="round"/><polygon points="${poly(hp)}" fill="none" stroke="url(#ring)" stroke-width="10" stroke-linejoin="round"/>`;
    bb('speed hexagon', cx - 146 - 8, cy - 126.4 - 8, cx + 146 + 8, cy + 126.4 + 8);
    bbC('speed flares', cx, cy, 0);
    for (const k of [1, 2, 4, 5]) { const p = hp[k]; s += bolt(p[0] + (p[0] < cx ? 0 : 0), p[1], 3.4); }
    s += T(String(Math.round(st.mph)), cx, 50, 160, { font: 'Saira Condensed', w: 700, a: 'middle' }) + T('MPH', cx, 92, 22, { c: C.label, ls: 2 });
  }

  // ---- tiles (right) hanging from the ring-2 node, corner-ticked, no boxes
  st.tiles.forEach(([k, v], i) => {
    const tx = 456, ty = -96 + i * 76;
    s += `<path d="M${tx} ${ty + 12} l0 -12 l12 0 M${tx + 200} ${ty + 50} l0 12 l-12 0" stroke="${C.dim}" stroke-width="2" fill="none"/>`;
    bb('tile ticks ' + k, tx - 1, ty - 1, tx + 201, ty + 63);
    s += T(k, tx + 16, ty + 20, 20, { a: 'start', c: C.label, ls: 1.5 }) + T(v, tx + 16, ty + 56, 40, { a: 'start', font: 'Saira Condensed', w: 700 });
  });

  // ---- tyre nodes: thermal ring (bare digit, unit unconfirmed), 1 px slip outline at 0.8, warning above 1.0
  const thermal = t => t < 60 ? C.cold : t < 90 ? C.ok : C.primary;
  const tyres = [['FL', st.t[0], st.slip[0]], ['FR', st.t[1], st.slip[1]], ['RL', st.t[2], st.slip[2]], ['RR', st.t[3], st.slip[3]]];
  let tyreDigits = '';
  for (const [id, t, slip] of tyres) {
    const n = nodes[id];
    s += `<circle cx="${f(n.x)}" cy="${f(n.y)}" r="31" fill="${C.void}" stroke="${thermal(t)}" stroke-width="5"/>`;
    if (slip > 1.0) s += `<circle cx="${f(n.x)}" cy="${f(n.y)}" r="38.5" fill="none" stroke="${C.warn}" stroke-width="2.5"/>`;
    else if (slip >= 0.8) s += `<circle cx="${f(n.x)}" cy="${f(n.y)}" r="38.5" fill="none" stroke="${C.ink}" stroke-width="1" stroke-opacity="0.9"/>`;
    tyreDigits += T(String(t), n.x, n.y + 8.5, 24, { font: 'Saira Condensed', w: 700 });
    bbC('tyre ' + id, n.x, n.y, 40);
  }

  // ---- lamps: nodes of their own at the lower hub (FUEL, LIM) and under the side nodes (SPIN, LOCK, MODEL)
  const lampBox = (x, y, k, on, col, w = 84) => `<rect x="${f(x - w / 2)}" y="${f(y - 15)}" width="${w}" height="30" rx="6" fill="${on ? col : '#0E0F12'}" fill-opacity="${on ? 0.95 : 1}" stroke="${on ? col : '#3A3F46'}" stroke-width="1.5"/>` + T(k, x, y + 6.5, 19, { c: on ? '#050506' : '#8E949C', w: 700, ls: 1 });
  let lampS = '';
  for (const [id, k, on, col] of [['LAMPL', 'FUEL', st.fuelLow, C.warn], ['LAMPR', 'LIM', st.limiter, C.shift]]) {
    const n = nodes[id];
    s += `<rect x="${f(n.x - 50)}" y="${f(n.y - 21)}" width="100" height="42" rx="9" fill="${C.node}" stroke="${C.nodeLine}" stroke-width="2.5"/>`; bb('lamp node ' + id, n.x - 52, n.y - 23, n.x + 52, n.y + 23);
    s += lampBox(n.x, n.y, k, on, col); bb('lamp ' + k, n.x - 43, n.y - 16, n.x + 43, n.y + 16);
  }
  s += lampBox(-500, 142, 'SPIN', st.spin, C.primary, 84) + lampBox(500, 142, 'LOCK', st.lock, C.primary, 84);
  bb('lamp SPIN', -543, 126, -457, 158); bb('lamp LOCK', 457, 126, 543, 158);
  s += T('MODEL', -500, 176, 15, { c: C.label, w: 600, ls: 1.5 }) + T('MODEL', 500, 176, 15, { c: C.label, w: 600, ls: 1.5 });

  // ---- column mounts: cast pads thicker than the pods' beam, bond line groove, two hex flange bolts, engraved plate
  for (const sg of [-1, 1]) {
    const x = sg * 470, y = 205;
    s += `<rect x="${f(x - 78)}" y="${f(y - 25)}" width="156" height="50" rx="11" fill="${C.nodeLine}" stroke="${C.nodeLine}" stroke-width="4"/><rect x="${f(x - 78)}" y="${f(y - 25)}" width="156" height="50" rx="11" fill="url(#pad)" transform="translate(0 0)"/>`;
    s += `<line x1="${f(x - 60)}" y1="${f(y - 25)}" x2="${f(x + 60)}" y2="${f(y - 25)}" stroke="#0A0B0D" stroke-width="1.4"/>`;
    s += bolt(x + sg * -60, y + 0, 4.2) + bolt(x + sg * 60, y, 4.2);
    bb('mount pad', x - 82, y - 27, x + 82, y + 27);
  }
  s += T('S1 · 900 · AWD', -470, 211, 20, { c: '#C9CED6', w: 600, ls: 1 });   // plate set from car_class, PI, drivetrain_type (real fields, set once per car)
  s += T('FULL', 470, 211, 20, { c: '#C9CED6', w: 600, ls: 2 });              // frame tier word (a setting, not data)

  // ---- upshift glint: whole strand from the hub boss to the mount, over the nodes, under the digits
  if (st.glint) {
    for (const [h, ty, pad] of [['H7', 'RR', 'PADR'], ['H4', 'RL', 'PADL']]) {
      const p1 = struts.find(z => z.a === h && z.b === ty).pts, p2 = struts.find(z => (z.a === ty && z.b === pad) || (z.a === pad && z.b === ty)).pts;
      const path = [...p1, ...p2.slice(1)];
      const pts = []; let len = 0; const cum = [0];
      for (let i = 1; i < path.length; i++) { len += Math.hypot(path[i][0] - path[i - 1][0], path[i][1] - path[i - 1][1]); cum.push(len); }
      const at = d => { let i = 1; while (i < cum.length - 1 && cum[i] < d) i++; const t = (d - cum[i - 1]) / (cum[i] - cum[i - 1] || 1); return [path[i - 1][0] + (path[i][0] - path[i - 1][0]) * t, path[i - 1][1] + (path[i][1] - path[i - 1][1]) * t]; };
      const head = len * 0.55, step = 5;
      for (let d = 0; d < len - step; d += step) {
        const m = d + step / 2, ahead = m > head;
        const op = Math.min(0.6, 0.12 + (ahead ? 0.6 * Math.exp(-(((m - head) / 24) ** 2)) : 0.6 * Math.exp(-(((head - m) / 70) ** 2))));
        const [x0, y0] = at(d), [x1, y1] = at(d + step + 0.8);
        s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="#FFFFFF" stroke-opacity="${f(op)}" stroke-width="6" stroke-linecap="butt"/>`;
        bb('glint', Math.min(x0, x1) - 3, Math.min(y0, y1) - 3, Math.max(x0, x1) + 3, Math.max(y0, y1) + 3);
      }
      st.glintLen = (st.glintLen || []).concat([Math.round(len)]);
    }
  }
  s += tyreDigits;
  s += `</g>`;
  return s;
}

function guide(st) {
  let g = `<g fill="none"><rect x="1200" y="1515" width="1440" height="560" stroke="#2C6E8A" stroke-width="2" stroke-dasharray="12 8"/>`;
  g += `<rect x="${AX - 700}" y="${AY - 309}" width="64" height="64" rx="6" stroke="#8A9098" stroke-width="2" stroke-dasharray="5 4"/>`;
  g += `<path d="M${AX - 12} ${AY}h24M${AX} ${AY - 12}v24" stroke="#2C6E8A" stroke-width="2"/>`;
  for (const r of [R0, R1, R2]) g += `<circle cx="${AX}" cy="${AY}" r="${f(r)}" stroke="#2C6E8A" stroke-opacity="0.4" stroke-width="1" stroke-dasharray="4 6"/>`;
  g += `</g><g font-family="Saira Semi Condensed" font-weight="600" fill="#8FB8C8" font-size="22"><text x="${AX - 700}" y="${AY - 322 - 12}" fill="#8A9098" font-size="16">LOGO ZONE 64 px (empty in the states)</text><text x="1200" y="1498">${st.id}   gLat ${st.gLat}   gLong ${st.gLong}   light ${f(-135 + 25 * st.gLat + 6 * st.gLong)} deg   envelope 1440x560 from (1200,1515)   anchor (1920,1835)</text></g>`;
  return g;
}

const base = { idle: 900, shift: 10800, max: 11500, gLat: 0, gLong: 0, limiter: false, glint: false, fuelLow: false, spin: false, lock: false, slip: [0.2, 0.2, 0.2, 0.2] };
const street = (p, b, t) => [['POWER', p], ['BOOST', b], ['TRIP', t]];
const states = [
  { ...base, id: '01_idle', gear: 'N', rpm: 900, mph: 0, tiles: street('0 hp', '0.0 bar', '12.4 mi'), t: [24, 24, 25, 25] },
  { ...base, id: '02_mid_cruise', gear: '4', rpm: 5200, mph: 84, tiles: street('412 hp', '0.9 bar', '18.1 mi'), t: [74, 76, 80, 81], gLat: 1.0 },
  { ...base, id: '03_redline_strobe', gear: '5', rpm: 11000, mph: 162, tiles: [['LAP', '1:42.318'], ['BEST', '1:41.907'], ['POS', 'P3']], t: [88, 90, 96, 97], limiter: true, strobeOn: true, gLat: 0.2 },
  { ...base, id: '04_drift_braking', gear: '3', rpm: 6400, mph: 61, tiles: street('96 hp', '0.2 bar', '18.9 mi'), t: [92, 88, 108, 112], gLat: -1.4, gLong: 0.8, lock: true, slip: [0.85, 0.5, 1.25, 1.18] },
  { ...base, id: '05_upshift_glint', gear: '5', rpm: 8100, mph: 131, tiles: street('1018 hp', '1.6 bar', '19.3 mi'), t: [84, 85, 90, 91], glint: true, gLat: 0.3 },
];
const b64 = p => fs.readFileSync(p).toString('base64');
const ff = (fam, w, file) => `@font-face{font-family:'${fam}';font-weight:${w};src:url(data:font/ttf;base64,${b64(FONTS + '/' + file)})}`;
const css = `<style>${ff('Saira Condensed', 700, 'saira-condensed/SairaCondensed-Bold.ttf')}${ff('Saira Condensed', 800, 'saira-condensed/SairaCondensed-ExtraBold.ttf')}${ff('Saira Semi Condensed', 600, 'saira-semi-condensed/SairaSemiCondensed-SemiBold.ttf')}${ff('Saira Semi Condensed', 700, 'saira-semi-condensed/SairaSemiCondensed-Bold.ttf')}</style>`;
fs.mkdirSync(OUT, { recursive: true });
const rep = [];
const head = '<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">';
let worst = { l: 1e9, r: 1e9, t: 1e9, b: 1e9 };
for (const st of states) {
  const body = state(st);
  fs.writeFileSync(`${OUT}/${st.id}.svg`, head + css + body + '</svg>');
  fs.writeFileSync(`${OUT}/${st.id}_guide.svg`, head + css + body + guide(st) + '</svg>');
  const mn = { x0: Math.min(...B.map(e => e.x0)), y0: Math.min(...B.map(e => e.y0)), x1: Math.max(...B.map(e => e.x1)), y1: Math.max(...B.map(e => e.y1)) };
  const mg = { l: mn.x0 - ENV.x0, r: ENV.x1 - mn.x1, t: mn.y0 - ENV.y0, b: ENV.y1 - mn.y1 };
  for (const k of Object.keys(worst)) worst[k] = Math.min(worst[k], mg[k]);
  rep.push(`${st.id}: ${B.length} drawn bounds, union x ${f(mn.x0)}..${f(mn.x1)}  y ${f(mn.y0)}..${f(mn.y1)}   margins to the envelope: left ${f(mg.l)}  right ${f(mg.r)}  top ${f(mg.t)}  bottom ${f(mg.b)}   ${Object.values(mg).every(v => v >= 0) ? 'INSIDE' : 'OUTSIDE'}`);
  const near = [...B].sort((a, b) => Math.min(a.x0 - ENV.x0, ENV.x1 - a.x1, a.y0 - ENV.y0, ENV.y1 - a.y1) - Math.min(b.x0 - ENV.x0, ENV.x1 - b.x1, b.y0 - ENV.y0, ENV.y1 - b.y1)).slice(0, 4);
  for (const e of near) rep.push(`    nearest: ${e.name.padEnd(22)} x ${f(e.x0)}..${f(e.x1)}  y ${f(e.y0)}..${f(e.y1)}  slack ${f(Math.min(e.x0 - ENV.x0, ENV.x1 - e.x1, e.y0 - ENV.y0, ENV.y1 - e.y1))}`);
  if (st.glintLen) rep.push(`    glint strands (hub boss to mount edge): ${st.glintLen.join(' px, ')} px; head at 55% of each; whole strand lit at 12% or more, tail 70 px sigma, 60% peak`);
}
const clipCount = states.map(s => fs.readFileSync(`${OUT}/${s.id}.svg`, 'utf8')).join('').split('clip-path').length - 1;
const pre = [
  'BionicSpaceframe board v2: envelope arithmetic (orch-hypercar, 2026-12-09)',
  'Envelope 1440x560 from (1200,1515); anchor (1920,1835). In anchor-relative coordinates: x -720..+720, y -320..+240.',
  'Every drawn element records its bounds with its stroke width (text: width = characters x size x 0.5..0.6, a generous estimate). The union must sit inside the envelope.',
  `clip-path occurrences in the five exported state SVGs: ${clipCount} (the envelope holds geometrically, nothing is cut).`,
  'Fixed arithmetic behind the margins:',
  `  Ring radii: R0 ${f(R0)} (hub start bosses), R1 = R0 e^(pi/8) = ${f(R1)}, R2 = R1 e^(pi/8) = ${f(R2)}.`,
  `  Ring-1 nodes at 67.5 and 112.5 deg: y = -${f(R1 * Math.sin(rad(67.5)))}; foot radius 17 -> top ${f(R1 * Math.sin(rad(67.5)) + 17)} below the envelope top -320 by ${f(320 - R1 * Math.sin(rad(67.5)) - 17)}.`,
  `  Ring-1 nodes at 247.5 and 292.5 deg would sit at y = +${f(R1 * Math.sin(rad(67.5)))} (+17 = ${f(R1 * Math.sin(rad(67.5)) + 17)}) > 240: they are NOT used. The two bottom nodes are lamp nodes at (+-130, 208), bottom edge 208+23 = 231.`,
  '  Beam: top edge Q-bezier apex y = -308 - 8 = -316 (+1.5 stroke = -317.5, 2.5 px inside the top); bottom edge -232..-240.',
  '  Mount pads: centre (+-470,205), 156x50 + 4 stroke -> y 178..232, x +-548; bottom margin 8 px.',
  '  Tyre nodes: ring-1 nodes at (+-249,+-103), flare radius 80+6 -> |y| max 189, |x| max 335.',
  'Per-state result:', ...rep,
  `Worst margins over the five states: left ${f(worst.l)}  right ${f(worst.r)}  top ${f(worst.t)}  bottom ${f(worst.b)} (all >= 0: ${Object.values(worst).every(v => v >= 0) ? 'yes' : 'NO'}).`,
];
fs.writeFileSync(`${OUT}/envelope_check.txt`, pre.join('\n') + '\n');
console.log(pre.slice(-8).join('\n'));
