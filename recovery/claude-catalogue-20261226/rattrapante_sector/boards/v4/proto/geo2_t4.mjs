// RattrapanteSector plate v2, second pass: clean creases, facets that face the softboxes, the hands, the crystal.
import * as L from './lib.mjs';
const { M, polar, rad, deg, clamp, smin, smax, ease, sweep, mesh, lathe, extrude, dome, facetBar, turned, moved, joined, teethArc, zoned, chamfered, crowned, polyField } = L;
export const FAN = 55, LIMIT = 20;
export const V = {
  cockpit: { tag: 'cockpit', env: [-720, -320, 1440, 560], piv: 640, rail: [878, 22], track: [826, 852], baton: [790, 822, 14], dbl: [9, 7], lens: [500, 740, 13], tip: 842, root: 380, mech: true },
  hood: { tag: 'hood', env: [-880, -220, 1760, 400], piv: 644, rail: [844, 20], track: [796, 820], baton: [762, 792, 12], dbl: [8, 6], lens: [516, 712, 13], tip: 812, root: 444, mech: false },
};
const TI = [0.62, 0.60, 0.575], TI_HI = [0.84, 0.825, 0.80], STEEL = [0.70, 0.675, 0.635], STEEL_HI = [0.88, 0.865, 0.835], ROSE = [0.88, 0.42, 0.235], ROSE_HI = [0.99, 0.56, 0.35], BRASS = [0.92, 0.60, 0.24];
/** Which view's ply maps the carbon reads (they cover the view's width). */
export const plyFor = v => Object.assign(PLY, { view: v.tag, tile: v.env[2], x0: v.env[0], y0: v.env[1] });
export const PLY = { dir: 'C:/Users/Terry/AppData/Local/Temp/claude/s/441424005305/scratchpad/proto/ply', view: 'cockpit', tile: 1440, x0: -720, y0: -320 };
const FC = 'D:/FH6/orchestrators/scrim/forged_carbon/forged_carbon_v3b_';
export const m = {
  rail: () => M.spun('rail_satin', TI, 0.28, { aniso: 0.8, grain: 0.9 }), railHi: () => M.polished('rail_polished', TI_HI, 0.12), railSlope: () => M.sunray('rail_slope', TI, 0.30, { aniso: 0.6, grain: 0.8 }),
  dark: () => M.matte('groove', [0.012, 0.012, 0.013], 0.6, { spec: 0.3 }), wall: () => M.matte('wall', [0.012, 0.012, 0.014]), recess: () => M.black('recess'),
  enamelK: () => M.enamel('enamel_black', [0.0035, 0.0035, 0.004], 0.35, { coat_rough: 0.06, sss: 0 }), enamelR: () => M.enamel('enamel_red', [0.20, 0.004, 0.008], 0.35, { coat_rough: 0.06, sss: 0 }),
  rose: () => M.bead('rose_satin', ROSE, 0.26, { grain: 0.8 }), roseHi: () => M.polished('rose_polished', ROSE_HI, 0.13),
  steel: () => M.brushed('steel_satin', STEEL, 0.30, { aniso: 0.75, grain: 0.7 }), steelHi: () => M.polished('steel_polished', STEEL_HI, 0.14), steelSpun: () => M.spun('steel_spun', STEEL, 0.28, { aniso: 0.85, grain: 0.7 }), steelMirror: () => M.polished('steel_mirror', STEEL_HI, 0.10),
  blued: () => M.polished('blued', [0.05, 0.17, 0.86], 0.20), bluedHi: () => M.polished('blued_edge', [0.10, 0.27, 0.95], 0.15),
  gold: () => M.spun('gilt', BRASS, 0.28, { aniso: 0.8 }), goldHi: () => M.polished('gilt_polished', [0.98, 0.76, 0.42], 0.14),
  floor: () => M.spun('perlage', [0.36, 0.355, 0.35], 0.24, { aniso: 0.94, grain: 0.7 }),
  carbon: () => M.forged('forged_carbon', `${FC}layout.png`, 1180, { coat: 1, coat_rough: 0.10, dark: 0.0025, light: 0.30, direction: `${FC}direction.png`, aniso: 0.55 }),
  geneva: () => M.metal('geneva', [0.24, 0.235, 0.235], 0.24, { finish: 'bead', grain: 0.8 }), plateEdge: () => M.polished('plate_edge', TI_HI, 0.13),
  // thin-ply carbon (ply.mjs): `at` is the part's own origin, `tint` the dyed quartz plies of the red sector (put on after the render)
  ply: (name, at, light, tint) => M.forged(name, `${PLY.dir}/map_${PLY.view}.png`, PLY.tile, { direction: `${PLY.dir}/dir_${PLY.view}.png`, origin_px: [PLY.x0 - at[0], -(PLY.y0 - at[1] + PLY.tile)], coat: 0, dark: 0.006, light, rough: 0.36, aniso: 0.62, sparkle: 1, pv: { at, lo: 0.006, hi: light, tint } }),
  setting: () => M.brushed('setting_satin', TI, 0.27, { aniso: 0.7, grain: 0.8 }), lume: () => M.matte('lume', [0.80, 0.76, 0.64], 0.8),
  ruby: () => M.jewel('ruby', [0.50, 0.004, 0.022], 1.1, 8.4, [1, 0.006, 0.005]), glass: () => ({ kind: 'dielectric', name: 'crystal', color: [0, 0, 0], rough: 0.03, spec: 0.98 }),
};
// ---------------- the rail: a stepped bezel (ref_06), every facet leaning 25 to 35 degrees so it faces a softbox
export function railProfile(v) {
  const [ro, w] = v.rail, k = w / 22, p = [], add = (q, z, mat, sharp = false) => p.push([ro - q * k, z, mat, sharp]);
  add(22, -8, 2, true); add(22, 0.2, 1, true); add(20.8, 0.9, 3, true); add(15.2, 3.8, 1, true); add(14.3, 4.2, 4, true); add(14.1, 1.6, 4, true); add(12.9, 1.6, 4, true); add(12.7, 6.4, 1, true); add(11.6, 7.1, 0, true);
  // the shoulder: from a nearly flat satin land it rolls over to the wall
  for (let i = 0; i <= 16; i++) { const t = i / 16, q = 11.6 - 11.6 * t; add(q, 7.1 + 1.1 * Math.sin(Math.min(1, t / 0.35) * Math.PI / 2) - 8.4 * Math.pow(Math.max(0, (t - 0.18) / 0.82), 2.4), t < 0.36 ? 0 : 1, i === 6 || i === 16); }
  add(0, -8, 2, true); return p;
}
export const rail = (v, at) => mesh('rail', at, 4, sweep(railProfile(v), -FAN, FAN, 660, 1, 2, 2.2), [m.rail(), m.railHi(), m.wall(), m.railSlope(), m.dark()]);
// ---------------- the chapter track: fired enamel with a meniscus at each border, held by a polished fillet on the inside
export function track(v, at, kind = 'enamel') {
  const K = kind === 'enamel' ? m.enamelK() : m.ply('ply_track', at, 0.16), R = kind === 'enamel' || kind === 'half' ? m.enamelR() : m.ply('ply_red', at, 0.55, [0.62, 0.035, 0.03]);
  const [ri, ro] = v.track, w = ro - ri, P = [[ri, -4, 1, true]];
  for (let i = 0; i <= 18; i++) { const t = i / 18, d = Math.min(t, 1 - t) * w, u = clamp(2.6 - d, 0, 2.6); P.push([ri + t * w, 0.3 + 3.0 * t + 1.5 * (Math.sqrt(2.6 * 2.6 - u * u) / 2.6), 0, i === 0 || i === 18]); }
  P.push([ro, -4, 1, true]); const s = (n, a, b, mt) => mesh(n, at, 0, sweep(P, a, b, Math.round((b - a) * 5), 0, 1, 1.2), [mt, m.wall()]);
  const F = [[ri - 2.6, -4, 1, true], [ri - 2.6, 1.6, 0, true], [ri - 1.7, 2.3, 0], [ri - 0.8, 2.3, 0], [ri, 1.6, 0, true], [ri, -4, 1, true]];
  return [s('track_black', -FAN, -0.05, K), s('track_red', 0.05, LIMIT - 0.1, R), s('track_after', LIMIT + 0.1, FAN, K), mesh('track_fillet', at, 0, sweep(F, -FAN, FAN, 500, 0, 1, 0), [m.railHi(), m.wall()])];
}
// ---------------- applied rose-gold batons: flat satin top, polished bevels (ref_06)
export const baton = v => facetBar(v.baton[0], v.baton[1], v.baton[2], 3.0, 5.4, v.baton[2] * 0.30, v.baton[2] * 0.34);
export const batonMats = () => [m.rose(), m.roseHi(), m.wall()];
export function rrect(cx, cy, w, h, r, seg = 8) { const o = []; for (const [sx, sy, a0] of [[1, 1, 0], [-1, 1, 90], [-1, -1, 180], [1, -1, 270]]) for (let i = 0; i <= seg; i++) { const a = rad(a0 + 90 * i / seg); o.push([cx + sx * (w / 2 - r) + r * Math.cos(a), cy + sy * (h / 2 - r) + r * Math.sin(a)]); } return o; }
export function doubleBaton(v, at) {
  const [w, gap] = v.dbl, off = (w + gap) / 2, r0 = v.baton[0], r1 = v.baton[1] + 2, out = [];
  for (const sg of [-1, 1]) { out.push(mesh(`double_${sg}`, at, 1, moved(facetBar(r0, r1, w, 3.6, 5.0, 2.4, 3.4), [sg * off, 0]), batonMats()));
    out.push(extrude(`inlay_${sg}`, rrect(sg * off, -(r0 + r1) / 2, 3.4, r1 - r0 - 9, 1.4, 4), 6.05, 0.12, 0, m.recess(), at)); }
  return out;
}
export const limiterStop = (v, at) => mesh('limiter_stop', at, 1, turned(facetBar(v.track[0] - 5, v.track[1] + 1.5, 4.6, 7, 7.8, 1.4, 1.6), LIMIT), [m.steel(), m.steelHi(), m.wall()]);
// ---------------- screws: a slightly crowned polished head in a dark well, a milled slot (ref_03)
export function screw(name, at, z, r, ang, mt, h = 3) {
  const c = Math.max(0.8, r * 0.16), head = [[r, 0, 1, true], [r, h - c * 0.6, 1, true], [r - c, h, 0, true], [r * 0.5, h + 0.16, 0], [0, h + 0.22, 0]];
  return [lathe(`${name}_well`, at, z - 0.2, [[r + 1.3, 0.05, 0, true], [r + 1.2, 0.3, 0, true], [r - 0.2, 0.3, 0, false]], [m.recess()]), lathe(`${name}_head`, at, z, head, [mt, mt]),
    extrude(`${name}_slot`, rrect(0, 0, 2 * r - 0.4, Math.max(1.2, r * 0.22), 0.3, 2), z + h + 0.22, 0.1, 0, m.recess(), at, ang)];
}
// ---------------- the movement (cockpit), anchor-relative unless said
export const MECH = { plate: 548, open: 492, col: [-300, 190, 34], scr: [300, 196], pivL: [-238, 173], rim: 480, land: [447, 473.5], jaw: 18.5, bar: [224.5, 254, 392], gold: [424, 437, 443], spoke: 22.5, boss: [454, 20], bottom: 239.2, lobes: [[374, 228, 13], [196, 229, 12]] };
const PIV = 640, pp = (r, d) => { const q = polar(r, d); return [q[0], q[1] + PIV]; };
export function plateField(x, y) {
  const rr = Math.hypot(x, y - PIV), [cx, cy, cr] = MECH.col, [sx, sy] = MECH.scr;
  let o = smax(MECH.plate - rr, cr + 13 - Math.hypot(x - cx, y - cy), 20); o = smax(o, 25 - Math.hypot(x - sx, y - sy), 18); o = smin(o, MECH.bottom - y, 6); return Math.min(o, rr - MECH.open);
}
export function mainPlate(kind) {
  // Cotes de Geneve: straight ribs 15 px apart, each a shallow roll, cut at 30 degrees
  const W = 17, c30 = Math.cos(rad(-30)), s30 = Math.sin(rad(-30)), wave = (x, y) => { const u = (x * c30 + y * s30) / W, f = u - Math.floor(u); return 0.17 * W / 4 * (1 - (2 * f - 1) * (2 * f - 1)); };
  const z = chamfered(0, 3.2, 0.55, 0, 1); if (kind === 'geneva') z[1].h = (x, y, d) => (wave(x, y) - 0.4) * ease(3.2, 4.6, d);
  return mesh('main_plate', [0, 0], 0, zoned([-374, 86, 374, 241], 0.5, -26, plateField, z, 2), [kind === 'ply' ? m.ply('ply_plate', [0, 0], 0.42) : kind === 'carbon' ? m.carbon() : m.geneva(), m.plateEdge(), m.wall()]);
}
export function perlage() {
  const out = [], r = 12, sx = 14, sy = 12; let k = 0;
  for (let j = 0, y = 140; y < 252; y += sy, j++) for (let x = -280 + (j % 2) * sx / 2; x <= 280; x += sx) { if (Math.hypot(x, y - PIV) > MECH.open + 10) continue; out.push(lathe(`pearl${k++}`, [x, y], -24 + k * 0.004, [[r, 0, 0, true], [0, 0.02, 0, false]], [m.floor()])); }
  return out;
}
/** A stroke through points [x, y, half width], smooth along its length (Catmull-Rom), as a distance field. */
export function stroke(P, n = 14) {
  const S = []; for (let i = 0; i + 1 < P.length; i++) { const p = [P[Math.max(0, i - 1)], P[i], P[i + 1], P[Math.min(P.length - 1, i + 2)]]; for (let k = 0; k < n; k++) { const t = k / n; S.push([0, 1, 2].map(c => 0.5 * (2 * p[1][c] + (p[2][c] - p[0][c]) * t + (2 * p[0][c] - 5 * p[1][c] + 4 * p[2][c] - p[3][c]) * t * t + (3 * p[1][c] - p[0][c] - 3 * p[2][c] + p[3][c]) * t * t * t))); } } S.push(P[P.length - 1]);
  return (x, y) => { let b = -1e9; for (let i = 0; i + 1 < S.length; i++) { const a = S[i], c = S[i + 1], ex = c[0] - a[0], ey = c[1] - a[1], t = clamp(((x - a[0]) * ex + (y - a[1]) * ey) / (ex * ex + ey * ey), 0, 1), v = a[2] + (c[2] - a[2]) * t - Math.hypot(x - a[0] - ex * t, y - a[1] - ey * t); if (v > b) b = v; } return b; };
}
/** A clamp lever in its closed pose (the shoe on the rim), with its pivot. */
export function lever(side) {
  const sg = side === 'l' ? -1 : 1, piv = side === 'l' ? MECH.pivL : MECH.scr, jaw = pp(MECH.rim + 9, sg * MECH.jaw), [cx, cy] = MECH.col, dl = Math.hypot(piv[0] - cx, piv[1] - cy), beak = [cx + (piv[0] - cx) / dl * 27.5, cy + (piv[1] - cy) / dl * 27.5];
  const S = side === 'l' ? stroke([[beak[0], beak[1], 1.8], [(beak[0] + piv[0]) / 2, (beak[1] + piv[1]) / 2, 5.5], [piv[0], piv[1], 8.5], [-208, 156, 8.2], [-180, 149, 7.4], [-160, 156, 6.4], [jaw[0], jaw[1], 5.6]])
    : stroke([[piv[0], piv[1], 9.5], [268, 176, 9.0], [232, 157, 8.6], [200, 147, 8.0], [175, 148, 7.0], [159, 158, 6.2], [jaw[0], jaw[1], 5.6]]);
  const f = (x, y) => { const rr = Math.hypot(x, y - PIV), th = sg * deg(Math.atan2(x, PIV - y)); let d = smax(S(x, y), (side === 'l' ? 15.5 : 17) - Math.hypot(x - piv[0], y - piv[1]), 9);
    const a = 4.6 - Math.abs(rr - (MECH.rim + 5.2)), b = (2.0 - Math.abs(th - MECH.jaw)) * rad(1) * rr; d = smax(d, smin(a, b, 2.5), 7); return Math.min(d, rr - MECH.rim - 0.5); };
  const b = side === 'l' ? [-286, 130, -128, 200] : [128, 128, 328, 222];
  return { mesh: moved(zoned(b, 0.4, 5, f, crowned(11.5, 2.4, 0.75, 5.5), 2), [-piv[0], -piv[1]]), piv };
}
export function leverParts(open) { const out = []; for (const s of ['l', 'r']) { const l = lever(s); out.push(mesh(`lever_${s}`, l.piv, 0, l.mesh, [m.steel(), m.steelHi(), m.wall()], (s === 'l' ? -1 : 1) * open[s]), ...screw(`lever_screw_${s}`, l.piv, 11.6, 9.0, s === 'l' ? 28 : -18, m.blued(), 3)); } return out; }
export function columnWheel() {
  const r = MECH.col[2], n = 14, p = 360 / n, rat = []; for (let i = 0; i < n; i++) rat.push(polar(r, i * p), polar(r - 0.8, (i + 0.14) * p), polar(r - 6.2, (i + 0.84) * p), polar(r - 6.2, (i + 0.93) * p));
  const cf = (x, y) => { const rr = Math.hypot(x, y), th = deg(Math.atan2(x, -y)), a = 360 / 7, dt = th - Math.round(th / a) * a; return smin(Math.min(25.4 - rr, rr - 12.6), (14.0 - Math.abs(dt)) * rad(1) * rr, 2.5); };
  return [mesh('ratchet', [0, 0], 0, zoned([-35, -35, 35, 35], 0.35, 1, polyField(rat), chamfered(5, 1.2), 2), [m.steelSpun(), m.steelHi(), m.wall()]), mesh('columns', [0, 0], 0, zoned([-27, -27, 27, 27], 0.35, 5, cf, crowned(16, 1.7, 0.5, 5), 2), [m.steelSpun(), m.steelHi(), m.wall()]), ...screw('column_screw', [0, 0], 9.5, 9.4, 24, m.blued(), 3.4)];
}
export function splitWheel(span) {
  const [l0, l1] = MECH.land, [br, bw] = MECH.boss, S = MECH.spoke;
  const f = (x, y) => { const rr = Math.hypot(x, y), th = deg(Math.atan2(x, -y)), t = th - Math.round(th / S) * S, land = Math.min(l1 - rr, rr - l0), sp = 6.4 - Math.abs(t) * rad(1) * rr, bx = polar(br, Math.round(th / S) * S); let d = smax(land, Math.min(sp, 470 - rr), 9); d = smax(d, bw - Math.hypot(x - bx[0], y - bx[1]), 8); return Math.min(d, l1 - rr, rr - 396); };
  const s = Math.sin(rad(span)), b = [-l1 * s, -l1 - 1, l1 * s, -396 * Math.cos(rad(span))];
  return [mesh('wheel_body', [0, 0], 0, zoned(b, 0.5, -3, f, crowned(2.6, 1.8, 0.7, 11), 2), [m.steelSpun(), m.steelHi(), m.wall()]), mesh('wheel_teeth', [0, 0], 0, teethArc(l1 - 1.6, 474, MECH.rim, 0.9, -span, span, -3, 1.4), [m.steelSpun(), m.steelHi()])];
}
export function goldWheel(span) {
  const [r0, r1, rt] = MECH.gold, p = [[r0, -2, 2, true], [r0, 0.8, 1, true], [r0 + 2.4, 2.1, 0, true], [r1 - 2.0, 2.1, 1, true], [r1, 1.0, 1, true], [r1, -2, 2, true]];
  return [mesh('gold_land', [0, 0], -15, sweep(p, -span, span, Math.round(span * 8), 0, 2, 0), [m.gold(), m.goldHi(), m.wall()]), mesh('gold_teeth', [0, 0], -15, teethArc(r1 - 1, r1, rt, 1.2, -span, span, -2, 1.0), [m.gold(), m.goldHi()])];
}
export function ruby() {
  const cup = [[14.6, 0, 1, true], [14.6, 2.0, 1, true], [12.6, 3.2, 0, true], [11.4, 3.2, 1, true]]; for (let i = 1; i <= 6; i++) { const a = i / 6 * Math.PI / 2; cup.push([11.4 - 3.4 * Math.sin(a), 3.2 - 2.4 * (1 - Math.cos(a)), 1, i === 6]); } cup.push([7.6, 0.5, 1, false]);
  const out = [lathe('chaton', [0, 0], 2.6, cup, [m.rose(), m.roseHi()]), dome('ruby', [0, 0], 3.0, 8.4, 3.6, 0.5, [m.ruby(), m.recess()])];
  for (let k = 0; k < 3; k++) out.push(...screw(`ruby_screw${k}`, polar(17.2, 180 + 120 * k), 2.8, 4.0, 40 + 70 * k, m.blued(), 2.2)); return out;
}
// ---------------- the top layer: the sapphire in its setting, the movement bar, the hands
export function lensField(v) { const [r0, r1, h] = v.lens; return (x, y) => { const rr = Math.hypot(x, y), th = deg(Math.atan2(x, -y)); return smin(Math.min(rr - r0, r1 - rr), (h - Math.abs(th)) * rad(1) * rr, 14); }; }
export function lensSetting(v, at) {
  const W = 14, [r0, r1, h] = v.lens, f = lensField(v), g = (x, y) => { const i = f(x, y); return Math.min(i + W / 2, W / 2 - i); }, s = (x, y) => W / 2 - f(x, y), xw = (r1 + 8) * Math.sin(rad(h)) + 9, b = [-xw, -r1 - 9, xw, -(r0 - 9) * Math.cos(rad(h)) + 2];
  // a polished lip either side of a rolled top; inside it steps down into a dark rebate that holds the crystal
  const Z = [{ to: 1.2, h: (x, y, d) => s(x, y) < W / 2 ? 2.5 : 5.2 - (1.2 - d) * 0.6, mat: 1 }, { to: Infinity, h: (x, y, d) => { const u = Math.max(0, 1 - (d - 1.2) / 5.8); return 5.6 + 4.2 * Math.sqrt(Math.max(0, 1 - u * u * 0.86)); }, mat: 0 }];
  return mesh('lens_setting', at, 14, zoned(b, 0.4, -2, g, Z, 2), [m.railHi(), m.railHi(), m.wall(), m.dark()]);
}
/** The sapphire: black, so only what it reflects is seen; a 6 px polished bevel round a flat face. */
export function crystal(v, at) { const [r0, r1, h] = v.lens, f = lensField(v), xw = r1 * Math.sin(rad(h)) + 2; return mesh('crystal', at, 14, zoned([-xw, -r1 - 1, xw, -r0 * Math.cos(rad(h)) + 1], 0.8, 0, (x, y) => f(x, y) - 6, [{ to: 6, h: (x, y, d) => 9.5 - (6 - d) * 0.5, mat: 0 }, { to: Infinity, h: () => 9.5, mat: 0 }], 0), [m.glass()]); }
export function bridgeField(x, y) {
  const [y0, y1, hx] = MECH.bar, r = 6.5, cy = (y0 + y1) / 2 + 1, hh = (y1 - y0) / 2 - 1; const qx = Math.abs(x) - (hx - r), qy = Math.abs(y - cy) - (hh - r); let f = r - Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) - Math.min(Math.max(qx, qy), 0);
  for (const [sx, sy, sr] of MECH.lobes) f = smax(f, sr - Math.hypot(Math.abs(x) - sx, y - sy), 16); return f;
}
export function bar() {
  const [y0, , hx] = MECH.bar, out = [mesh('bar', [0, 0], 14, zoned([-hx - 1, y0 - 24, hx + 1, 255], 0.45, 0, bridgeField, crowned(9, 2.4, 0.7, 6), 2), [m.setting(), m.railHi(), m.wall()])];
  for (const [i, [sx, sy]] of MECH.lobes.entries()) for (const sg of [-1, 1]) out.push(...screw(`bar_screw${i}${sg}`, [sg * sx, sy], 23.4, 6.2, [20, 75, -30, 50][i * 2 + (sg + 1) / 2], m.blued(), 1.6)); return out;
}
/** The main hand: a rose-gold lance, a polished bevel all round, a satin land and the lume in its slot. Upright, pivot-relative. */
export function lance(v) {
  const b0 = 0.66 * v.tip, b1 = 0.9 * v.tip, w0 = 5.2, w1 = 11, P = [[-w0, -v.root], [-w0, -b0], [-w1, -b1], [0, -v.tip], [w1, -b1], [w0, -b0], [w0, -v.root]];
  const I = [[-1.5, -(b0 + 14)], [-6.4, -(b1 - 1)], [0, -(v.tip - 21)], [6.4, -(b1 - 1)], [1.5, -(b0 + 14)]], fo = polyField(P), fi = polyField(I);
  const f = (x, y) => Math.min(fo(x, y), -fi(x, y)), top = 6;
  return { body: zoned([-13, -v.tip - 1, 13, -v.root + 1], 0.35, 0, f, [{ to: 1.9, h: (x, y, d) => fo(x, y) < -fi(x, y) ? top - (1.9 - d) * 0.6 : top - Math.max(0, 0.7 - d) * 0.8, mat: 1 }, { to: Infinity, h: () => top, mat: 0 }], 2), lume: I, P };
}
export function mainHand(v, at, a) { const l = lance(v); return [mesh('hand', at, 20, l.body, [m.rose(), m.roseHi(), m.wall()], a), extrude('hand_lume', l.lume.map(([x, y]) => [x, y]), 20, 4.6, 0, m.lume(), at, a)]; }
/** The split hand: blued steel, two facets meeting on a ridge. */
export function splitHand(v, at, a) {
  const r0 = v.root, r1 = v.tip + 3, w0 = 2.9, w1 = 2.3, wt = 0.6, rs = [r0, r0 + (r1 - r0) * 0.55, r1 - 26, r1], ws = [w0, w1, w1 * 0.8, wt], V3 = [], F = [], Mt = [];
  for (let i = 0; i < rs.length; i++) V3.push([-ws[i], -rs[i], 0], [-ws[i], -rs[i], 1.2], [0, -rs[i], 1.2 + ws[i] * 0.62], [ws[i], -rs[i], 1.2], [ws[i], -rs[i], 0]);
  for (let i = 0; i + 1 < rs.length; i++) for (let k = 0; k < 4; k++) { F.push([i * 5 + k, i * 5 + k + 1, (i + 1) * 5 + k + 1, (i + 1) * 5 + k]); Mt.push(k === 0 || k === 3 ? 1 : 0); }
  return [mesh('split_hand', at, 27, { verts: V3, faces: F, mats: Mt, smooth: false }, [m.bluedHi(), m.wall()], a)];
}
