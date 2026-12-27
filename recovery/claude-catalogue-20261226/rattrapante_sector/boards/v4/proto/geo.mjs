// RattrapanteSector plate v2 prototype: the parts, in true heights (px over the dial plane).
import * as L from './lib.mjs';
const { M, polar, rad, deg, clamp, smin, smax, ease, roundOver, cast, sweep, mesh, lathe, extrude, dome, facetBar, turned, moved, joined, teethArc } = L;
export const FAN = 55, LIMIT = 20;
export const V = {
  cockpit: { tag: 'cockpit', env: [-720, -320, 1440, 560], piv: 640, rail: [878, 22], track: [826, 852], baton: [790, 822, 14], dbl: [9, 7], lens: [500, 740, 13], tip: 842, root: 380, mech: true },
  hood: { tag: 'hood', env: [-880, -220, 1760, 400], piv: 644, rail: [844, 20], track: [796, 820], baton: [762, 792, 12], dbl: [8, 6], lens: [516, 712, 13], tip: 812, root: 444, mech: false },
};
// ---------------- materials (real metal colours; the rig is exposed 3 stops down and the grade rolls the highlights off)
const TI = [0.62, 0.60, 0.575], TI_HI = [0.80, 0.785, 0.76], STEEL = [0.672, 0.637, 0.585], ROSE = [0.80, 0.45, 0.33], ROSE_HI = [0.96, 0.60, 0.45], BRASS = [0.90, 0.62, 0.30];
export const m = {
  rail: () => M.spun('rail_satin', TI, 0.30, { aniso: 0.75, grain: 0.7 }),
  railHi: () => M.polished('rail_polished', TI_HI, 0.12),
  railSlope: () => M.sunray('rail_slope', TI, 0.34, { aniso: 0.55, grain: 0.6 }),
  dark: () => M.matte('groove', [0.012, 0.012, 0.013], 0.6, { spec: 0.3 }),
  wall: () => M.matte('wall', [0.012, 0.012, 0.014]),
  enamelK: () => M.enamel('enamel_black', [0.0035, 0.0035, 0.004], 0.35, { coat_rough: 0.05, sss: 0 }),
  enamelR: () => M.enamel('enamel_red', [0.16, 0.005, 0.008], 0.35, { coat_rough: 0.05 }),
  rose: () => M.bead('rose_satin', ROSE, 0.26, { grain: 0.8 }),
  roseHi: () => M.polished('rose_polished', ROSE_HI, 0.13),
  steel: () => M.brushed('steel_satin', STEEL, 0.32, { aniso: 0.7, grain: 0.6 }),
  steelHi: () => M.polished('steel_polished', [0.80, 0.78, 0.74], 0.10),
  steelSpun: () => M.spun('steel_spun', STEEL, 0.28, { aniso: 0.85, grain: 0.7 }),
  blued: () => M.polished('blued', [0.035, 0.085, 0.42], 0.12),
  recess: () => M.black('recess'),
  gold: () => M.spun('gilt', BRASS, 0.30, { aniso: 0.8 }),
  goldHi: () => M.polished('gilt_polished', [0.97, 0.72, 0.38], 0.14),
  floor: () => M.spun('perlage', [0.13, 0.13, 0.14], 0.30, { aniso: 0.92, grain: 0.7 }),
  carbon: () => M.forged('forged_carbon', 'D:/FH6/orchestrators/scrim/forged_carbon/forged_carbon_v3b_layout.png', 620, { coat: 1, coat_rough: 0.10, dark: 0.0025, light: 0.26, direction: 'D:/FH6/orchestrators/scrim/forged_carbon/forged_carbon_v3b_direction.png', aniso: 0.55 }),
  plateEdge: () => M.polished('plate_edge', [0.52, 0.51, 0.49], 0.14),
  setting: () => M.bead('setting_satin', TI, 0.30, { grain: 0.8 }),
  ruby: () => M.jewel('ruby', [0.42, 0.004, 0.022], 3.2, 7.4, [1, 0.006, 0.005]),
};

// ---------------- the rail: a stepped bezel (ref_06): polished shoulder, satin crown, polished step, dark groove, brushed slope
export function railProfile(v) {
  const [ro, w] = v.rail, k = w / 22, r = q => ro - q * k, p = [];
  const add = (q, z, mat, sharp = false) => p.push([r(q), z, mat, sharp]);
  // from the inside out (the lathe runs with r growing)
  add(22, -8, 2, true); add(22, 0.4, 1, true);            // inner lip
  add(21.2, 1.4, 3, true);                                // brushed slope (rehaut) up to the groove
  add(14.6, 7.4, 1, true); add(13.9, 7.6, 4, true);       // its polished lip
  add(13.6, 4.6, 4, true); add(12.3, 4.6, 4, true);       // groove
  add(12.0, 8.8, 1, true); add(10.9, 10.2, 0, true);      // polished step
  add(9.0, 10.7, 0); add(7.0, 10.8, 0, true);             // satin crown
  for (let i = 1; i <= 8; i++) { const a = i / 8 * Math.PI / 2; add(7 - 7 * Math.sin(a), 1.6 + 9.2 * Math.cos(a), 1, i === 8); }  // polished shoulder
  add(0, -8, 2, true); return p;
}
export const rail = (v, at) => mesh('rail', at, 4, sweep(railProfile(v), -FAN, FAN, 660, 1, 2, 2.2), [m.rail(), m.railHi(), m.wall(), m.railSlope(), m.dark()]);

// ---------------- the chapter track: fired enamel, sloped to the rail, its borders drawn up into a round meniscus
export function trackProfile(v) {
  const [ri, ro] = v.track, p = [[ri, -4, 2, true]], w = ro - ri;
  for (let i = 0; i <= 16; i++) { const t = i / 16, d = Math.min(t, 1 - t) * w; p.push([ri + t * w, 0.2 + 5.4 * t + roundOver(d, 2.2) * 0.55, 0, i === 0 || i === 16]); }
  p.push([ro, -4, 2, true]); return p;
}
export function track(v, at) {
  const P = trackProfile(v), s = (n, a, b, mt) => mesh(n, at, 0, sweep(P, a, b, Math.round((b - a) * 5), 0, 2, 1.2), [mt, m.wall(), m.wall()]);
  return [s('track_black', -FAN, -0.06, m.enamelK()), s('track_red', 0.06, LIMIT - 0.1, m.enamelR()), s('track_after', LIMIT + 0.1, FAN, m.enamelK())];
}
// ---------------- applied rose-gold batons, flat top with bevels all round (ref_06)
export const baton = v => facetBar(v.baton[0], v.baton[1], v.baton[2], 1.6, 5.4, v.baton[2] * 0.30, v.baton[2] * 0.42);
export const batonMats = () => [m.rose(), m.roseHi(), m.wall()];
export function doubleBaton(v, at) {
  const [w, gap] = v.dbl, off = (w + gap) / 2, r0 = v.baton[0], r1 = v.baton[1] + 2, out = [];
  for (const sg of [-1, 1]) {
    out.push(mesh(`double_${sg}`, at, 1, moved(facetBar(r0, r1, w, 1.6, 5.4, 2.1, 3.2), [sg * off, 0]), batonMats()));
    out.push(extrude(`inlay_${sg}`, rrect(sg * off, -(r0 + r1) / 2, 3.4, r1 - r0 - 9, 1.4, 4), 6.35, 0.12, 0, m.recess(), at));
  }
  return out;
}
export function rrect(cx, cy, w, h, r, seg = 8) { const o = []; for (const [sx, sy, a0] of [[1, 1, 0], [-1, 1, 90], [-1, -1, 180], [1, -1, 270]]) for (let i = 0; i <= seg; i++) { const a = rad(a0 + 90 * i / seg); o.push([cx + sx * (w / 2 - r) + r * Math.cos(a), cy + sy * (h / 2 - r) + r * Math.sin(a)]); } return o; }
export const limiterStop = (v, at) => mesh('limiter_stop', at, 1, turned(facetBar(v.track[0] - 5, v.track[1] + 1.5, 4.2, 6, 8.6, 1.2, 1.6), LIMIT), [m.steel(), m.steelHi(), m.wall()]);

// ---------------- screws: a chamfered flat head in a dark well, a milled slot (ref_03)
export function screw(name, at, z, r, ang, mt, h = 3) {
  const head = [[r, 0, 1, true], [r, h - 0.9, 1, true], [r - 0.9, h, 0, true], [0, h, 0, false]];
  return [lathe(`${name}_well`, at, z - 0.2, [[r + 1.3, 0.05, 0, true], [r + 1.2, 0.3, 0, true], [r - 0.2, 0.3, 0, false]], [m.recess()]),
    lathe(`${name}_head`, at, z, head, [mt, mt]),
    extrude(`${name}_slot`, rrect(0, 0, 2 * r - 0.6, Math.max(1.2, r * 0.24), 0.3, 2), z + h + 0.02, 0.1, 0, m.recess(), at, ang)];
}

// ---------------- the movement (cockpit): everything pivot-relative unless it says anchor
export const MECH = { plate: 548, open: 492, col: [-300, 190, 34], scr: [300, 196], pivL: -27, armR: 522, rim: 480, land: [447, 473.5], jaw: 18.5, bar: [225, 239.6, 392], gold: [424, 437, 443], spoke: 22.5, boss: [454, 20], bottom: 239.2 };
const PIV = 640;
/** Anchor-relative distance (positive inside) of the main plate: the movement disc with a lobe for the column wheel and one for the lever screw. */
export function plateField(x, y) {
  const rr = Math.hypot(x, y - PIV), [cx, cy, cr] = MECH.col, [sx, sy] = MECH.scr;
  let o = smax(MECH.plate - rr, cr + 13 - Math.hypot(x - cx, y - cy), 16); o = smax(o, 24 - Math.hypot(x - sx, y - sy), 14);
  o = smin(o, MECH.bottom - y, 8); return Math.min(o, rr - MECH.open);
}
export function mainPlate(kind) {
  const b = [-372, 88, 372, 241], step = 0.6, H = 0;
  const h = (x, y, d) => H - (d < 2.6 ? 2.6 - d : 0);
  return mesh('main_plate', [0, 0], 0, cast(b, step, -26, plateField, h, (x, y, d) => d < 2.6 ? 1 : 0), [kind === 'carbon' ? m.carbon() : m.steelSpun(), m.plateEdge(), m.wall()]);
}
/** The movement floor under the wheels: rows of overlapping pearled spots (perlage). */
export function perlage() {
  const out = [], r = 11, sx = 13, sy = 11.5; let k = 0;
  for (let j = 0, y = 142; y < 250; y += sy, j++) for (let x = -276 + (j % 2) * sx / 2; x <= 276; x += sx) { if (Math.hypot(x, y - PIV) > MECH.open + 9) continue; out.push(lathe(`pearl${k++}`, [x, y], -26 + k * 0.004, [[r, 0, 0, true], [0, 0.02, 0, false]], [m.floor()])); }
  return out;
}
const capsule = (x, y, a, b, w0, w1) => { const ex = b[0] - a[0], ey = b[1] - a[1], t = clamp(((x - a[0]) * ex + (y - a[1]) * ey) / (ex * ex + ey * ey), 0, 1); return w0 + (w1 - w0) * t - Math.hypot(x - a[0] - ex * t, y - a[1] - ey * t); };
const pp = (r, d) => { const q = polar(r, d); return [q[0], q[1] + PIV]; };
/** A clamp lever, anchor-relative, turned `open` degrees about its pivot (0 = the jaw bites the rim). */
export function lever(side, open) {
  const sg = side === 'l' ? -1 : 1, R = MECH.armR, piv = side === 'l' ? pp(R + 2, MECH.pivL) : MECH.scr, a1 = side === 'l' ? -MECH.pivL : 34.4;
  const [cx, cy] = MECH.col, dl = Math.hypot(piv[0] - cx, piv[1] - cy), tail = [cx + (piv[0] - cx) / dl * 27, cy + (piv[1] - cy) / dl * 27];
  const so = Math.sin(rad(open * sg)), co = Math.cos(rad(open * sg));
  const f = (X, Y) => {                                            // back into the closed pose
    const dx = X - piv[0], dy = Y - piv[1], x = piv[0] + dx * co + dy * so, y = piv[1] - dx * so + dy * co;
    const rr = Math.hypot(x, y - PIV), th = sg * deg(Math.atan2(x, PIV - y));
    const u = clamp((th - 21) / (a1 - 21), 0, 1), arc = (6.6 + 3.2 * u) - (th < 21 || th > a1 ? Math.hypot(rr - R, (th < 21 ? 21 - th : th - a1) * rad(1) * rr) : Math.abs(rr - R));
    let d = arc; d = smax(d, 15.5 - Math.hypot(x - piv[0], y - piv[1]), 10);
    d = smax(d, capsule(x, y, pp(R, sg * 21), pp(MECH.rim + 9, sg * MECH.jaw), 6.6, 6.0), 7);
    // the jaw's shoe: a short arc concentric with the rim
    const shoe = Math.min(5.2 - Math.abs(rr - (MECH.rim + 6)), (1.55 - Math.abs(th - MECH.jaw)) * rad(1) * rr); d = smax(d, smin(shoe, shoe + 0.01, 2), 4);
    if (side === 'l') d = smax(d, capsule(x, y, piv, tail, 9, 2.6), 6);
    return Math.min(d, rr - MECH.rim - 0.4);
  };
  const xs = side === 'l' ? [-292, -128] : [128, 330], b = [xs[0], 118, xs[1], 226];
  return { mesh: cast(b, 0.45, 5, f, (x, y, d) => 11.5 - (d < 2.3 ? (2.3 - d) * 0.95 : 0), (x, y, d) => d < 2.3 ? 1 : 0), piv };
}
export function leverParts(open) {
  const out = [];
  for (const s of ['l', 'r']) { const l = lever(s, open[s]); out.push(mesh(`lever_${s}`, [0, 0], 0, l.mesh, [m.steel(), m.steelHi(), m.wall()])); out.push(...screw(`lever_screw_${s}`, l.piv, 11.6, 9.2, s === 'l' ? 28 : -18, m.blued(), 3)); }
  return out;
}
/** The column wheel, centred on itself: a 14-tooth ratchet, seven standing columns, a blued screw (ref_14). */
export function columnWheel() {
  const r = MECH.col[2], rat = []; for (let i = 0; i < 14; i++) { const p = 360 / 14; rat.push(polar(r, i * p), polar(r - 1.2, (i + 0.18) * p), polar(r - 6.5, (i + 0.86) * p), polar(r - 6.5, (i + 0.95) * p)); }
  const out = [extrude('ratchet', rat, 1, 4, 0.7, m.steelSpun())];
  out.push(lathe('column_base', [0, 0], 4.8, [[26.5, 0, 1, true], [26.5, 1.4, 1, true], [25.7, 2.0, 0, true], [0, 2.0, 0, false]], [m.steelSpun(), m.steelHi()]));
  const col = p => { const a = 360 / 7 * p, f = (x, y) => { const rr = Math.hypot(x, y), th = deg(Math.atan2(x, -y)); let dt = ((th - a + 540) % 360) - 180; return smin(Math.min(25.2 - rr, rr - 13.4), (13.2 - Math.abs(dt)) * rad(1) * rr, 2); };
    return cast([-27, -27, 27, 27], 0.4, 6, f, (x, y, d) => 17 - (d < 1.5 ? 1.5 - d : 0), (x, y, d) => d < 1.5 ? 1 : 0); };
  out.push(mesh('columns', [0, 0], 0, joined([0, 1, 2, 3, 4, 5, 6].map(col)), [m.steel(), m.steelHi(), m.wall()]));
  out.push(...screw('column_screw', [0, 0], 9.5, 9.4, 24, m.blued(), 3.4)); return out;
}
/** The split-seconds wheel (pivot-relative): 0.9 degree teeth, a satin land with polished edges, spokes with bosses; it repeats every 22.5 degrees. */
export function splitWheel(span) {
  const [l0, l1] = MECH.land, [br, bw] = MECH.boss, S = MECH.spoke;
  const f = (x, y) => {
    const rr = Math.hypot(x, y), th = deg(Math.atan2(x, -y)), t = th - Math.round(th / S) * S;
    const land = Math.min(l1 - rr, rr - l0), sp = 6.2 - Math.abs(t) * rad(1) * rr, bx = polar(br, Math.round(th / S) * S), boss = bw - Math.hypot(x - bx[0], y - bx[1]);
    let d = smax(land, Math.min(sp, 470 - rr), 9); d = smax(d, boss, 8); return Math.min(d, l1 - rr, rr - 396);
  };
  const s = Math.sin(rad(span)), b = [-l1 * s, -l1 - 1, l1 * s, -396 * Math.cos(rad(span))];
  const body = cast(b, 0.5, -3, f, (x, y, d) => 2.6 - (d < 1.7 ? (1.7 - d) * 0.9 : 0), (x, y, d) => d < 1.7 ? 1 : 0);
  const out = [mesh('wheel_body', [0, 0], 0, body, [m.steelSpun(), m.steelHi(), m.wall()]), mesh('wheel_teeth', [0, 0], 0, teethArc(l1 - 1.6, 474, MECH.rim, 0.9, -span, span, -3, 1.7), [m.steelSpun(), m.steelHi()])];
  for (let k = -3; k <= 3; k++) { const a = k * S; if (Math.abs(a) > span + 3) continue; out.push(...screw(`wheel_pin${k}`, polar(br, a), 2.6, 5.2, 35 + a, m.steelHi(), 2)); }
  return out;
}
/** The gilt chronograph wheel under it: 1.2 degree teeth and a satin land. */
export function goldWheel(span) {
  const [r0, r1, rt] = MECH.gold, p = [[r0, -2, 2, true], [r0, 1.2, 1, true], [r0 + 1.4, 2.4, 0, true], [r1 - 1.2, 2.4, 1, true], [r1, 1.4, 1, true], [r1, -2, 2, true]];
  return [mesh('gold_land', [0, 0], -17, sweep(p, -span, span, Math.round(span * 8), 0, 2, 0), [m.gold(), m.goldHi(), m.wall()]), mesh('gold_teeth', [0, 0], -17, teethArc(r1 - 1, r1, rt, 1.2, -span, span, -2, 1.4), [m.gold(), m.goldHi()])];
}
/** The ruby in its rose-gold chaton, held by three blued screws (ref_03), centred on the ruby. */
export function ruby() {
  const cup = [[13.6, 0, 1, true], [13.6, 2.4, 1, true], [12.6, 3.4, 0, true], [10.9, 3.5, 1, true]];
  for (let i = 1; i <= 6; i++) { const a = i / 6 * Math.PI / 2; cup.push([10.9 - 3.6 * Math.sin(a), 3.5 - 2.6 * (1 - Math.cos(a)), 1, i === 6]); } cup.push([6.8, 0.6, 1, false]);
  const out = [lathe('chaton', [0, 0], 2.6, cup, [m.rose(), m.roseHi()]), dome('ruby', [0, 0], 3.0, 7.4, 4.2, 0.6, [m.ruby(), m.recess()])];
  for (let k = 0; k < 3; k++) out.push(...screw(`ruby_screw${k}`, polar(16.4, 180 + 120 * k), 2.8, 4.1, 40 + 70 * k, m.blued(), 2.2)); return out;
}
// ---------------- the top layer: the sapphire's setting and the movement bar
export function lensSetting(v, at) {
  const [r0, r1, h] = v.lens, W = 11.5, f = (x, y) => { const rr = Math.hypot(x, y), th = deg(Math.atan2(x, -y)), i = smin(Math.min(rr - r0, r1 - rr), (h - Math.abs(th)) * rad(1) * rr, 14); return i; };
  const g = (x, y) => { const i = f(x, y); return Math.min(i + W / 2, W / 2 - i); }, s = (x, y) => W / 2 - f(x, y);   // s: 0 at the inner border, W at the outer
  const z = (x, y) => { const t = s(x, y); return t < 1.1 ? 1.5 : t < 4.0 ? 2 + (t - 1.1) * 2.1 : t < 8.8 ? 8.4 : 8.4 - (2.7 - roundOver(clamp(W - t, 0, 2.7), 2.7)); };
  const xw = (r1 + 8) * Math.sin(rad(h)) + 9;
  const c = cast([-xw, -r1 - 8, xw, -(r0 - 8) * Math.cos(rad(h)) + 2], 0.45, -2, g, z, (x, y) => { const t = s(x, y); return t < 1.1 ? 3 : t < 4.0 ? 1 : t < 8.8 ? 0 : 1; });
  return mesh('lens_setting', at, 14, c, [m.setting(), m.railHi(), m.wall(), m.dark()]);
}
export function bar() {
  const [y0, y1, hx] = MECH.bar, cy = (y0 + y1) / 2, hh = (y1 - y0) / 2, r = 6.5;
  const f = (x, y) => { const qx = Math.abs(x) - (hx - r), qy = Math.abs(y - cy) - (hh - r); return r - Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) - Math.min(Math.max(qx, qy), 0); };
  const c = cast([-hx - 1, y0 - 1, hx + 1, y1 + 1], 0.45, 0, f, (x, y, d) => 9 - (d < 2.4 ? 2.4 - d : 0), (x, y, d) => d < 2.4 ? 1 : 0), out = [mesh('bar', [0, 0], 14, c, [m.steel(), m.railHi(), m.wall()])];
  for (const [i, x] of [-376, -190, 190, 376].entries()) out.push(...screw(`bar_screw${i}`, [x, cy], 23, 4.6, [20, 75, -30, 50][i], m.blued(), 1.6)); return out;
}
