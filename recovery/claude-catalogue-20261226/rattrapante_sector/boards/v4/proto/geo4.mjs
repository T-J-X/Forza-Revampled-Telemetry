// RattrapanteSector plate v2, second pass: clean creases, facets that face the softboxes, the hands, the crystal.
import * as L from './lib.mjs';
const { M, polar, rad, deg, clamp, smin, smax, ease, sweep, mesh, lathe, extrude, dome, facetBar, turned, moved, joined, teethArc, zoned, chamfered, crowned, polyField } = L;
export const FAN = 55, LIMIT = 20;
export const V = {
  cockpit: { tag: 'cockpit', env: [-720, -320, 1440, 560], piv: 640, rail: [878, 22], track: [826, 852], baton: [794, 822, 14], dbl: [12, 4], lens: [500, 730, 13], tip: 842, root: 380, mech: true, count: [-455, 170] },
  hood: { tag: 'hood', env: [-880, -220, 1760, 400], piv: 644, rail: [844, 20], track: [796, 820], baton: [766, 792, 12], dbl: [10, 4], lens: [510, 702, 13], tip: 812, root: 444, mech: false, count: [-369, 112] },
};
const TI = [0.62, 0.60, 0.575], TI_HI = [0.84, 0.825, 0.80], STEEL = [0.655, 0.68, 0.70], STEEL_HI = [0.85, 0.87, 0.885], ROSE = [0.90, 0.415, 0.205], ROSE_HI = [0.98, 0.53, 0.285], BRASS = [0.92, 0.60, 0.24];
/** Which view's ply maps the carbon reads (they cover the view's width). */
export const plyFor = v => Object.assign(PLY, { view: v.tag, tile: v.env[2], x0: v.env[0], y0: v.env[1] });
export const PLY = { dir: 'C:/Users/Terry/AppData/Local/Temp/claude/s/441424005305/scratchpad/proto/ply', view: 'cockpit', tile: 1440, x0: -720, y0: -320 };
const FC = 'D:/FH6/orchestrators/scrim/forged_carbon/forged_carbon_v3b_';
export const m = {
  rail: () => M.spun('rail_satin', TI, 0.28, { aniso: 0.8, grain: 0.9 }), railHi: () => M.polished('rail_polished', TI_HI, 0.12), railSlope: () => M.sunray('rail_slope', TI, 0.30, { aniso: 0.6, grain: 0.8 }),
  dark: () => M.matte('groove', [0.012, 0.012, 0.013], 0.6, { spec: 0.3 }), wall: () => M.matte('wall', [0.012, 0.012, 0.014]), recess: () => M.black('recess'), lumeOff: () => M.matte('lume_off', [0.050, 0.0475, 0.0415], 0.65, { spec: 0.4 }),
  enamelK: () => M.enamel('enamel_black', [0.0035, 0.0035, 0.004], 0.35, { coat_rough: 0.06, sss: 0 }), enamelR: () => M.enamel('enamel_red', [0.20, 0.004, 0.008], 0.35, { coat_rough: 0.06, sss: 0 }),
  // the track: plain satin black lacquer (RM 50-03 prints its scale on a plain black flange), its red sector the same lacquer in oxblood
  satinK: () => M.matte('lacquer_black', [0.0035, 0.0035, 0.004], +(process.env.LAC || 0.26)), satinR: () => M.matte('lacquer_red', [0.20, 0.004, 0.008], +(process.env.LAC || 0.26)),
  pinTop: () => M.polished('pin_top', STEEL_HI, +(process.env.PIN_R || 0.30)), bowl: () => M.polished('rose_bowl', ROSE_HI, +(process.env.BOWL_R || 0.16)), rose: () => M.polished('rose_satin', ROSE, +(process.env.ROSE_R || 0.19)), roseHi: () => M.polished('rose_polished', ROSE_HI, 0.13),
  steel: () => M.brushed('steel_satin', STEEL, 0.30, { aniso: 0.75, grain: 0.7 }), steelHi: () => M.polished('steel_polished', STEEL_HI, 0.14), steelSpun: () => M.spun('steel_spun', STEEL, 0.28, { aniso: 0.85, grain: 0.7 }), wheel: () => M.spun('steel_wheel', STEEL, +(process.env.WHEEL_R || 0.30), { aniso: 0.88, grain: 0.8 }), bridge: () => M.brushed('bridge_grain', TI, 0.36, { aniso: 0.8, grain: 0.9 }), arm: () => M.brushed('arm_grain', STEEL, 0.40, { aniso: 0.75, grain: +(process.env.ARM_G || 0.8) }), steelMirror: () => M.polished('steel_mirror', STEEL_HI, 0.10),
  blued: () => M.polished('blued', [0.075, 0.20, 0.56], 0.18), bluedHi: () => M.polished('blued_edge', [0.065, 0.18, 0.52], 0.15),
  gold: () => M.spun('gilt', BRASS, 0.28, { aniso: 0.8 }), goldHi: () => M.polished('gilt_polished', [0.98, 0.76, 0.42], 0.14),
  floor: () => M.matte('floor', [0.010, 0.010, 0.011], 0.6, { spec: 0.2 }), wheelHi: () => M.polished('wheel_edge', STEEL_HI, +(process.env.WEDGE || 0.24)),
  carbon: () => M.forged('forged_carbon', `${FC}layout.png`, 1180, { coat: 1, coat_rough: 0.10, dark: 0.0025, light: 0.30, direction: `${FC}direction.png`, aniso: 0.55 }),
  geneva: () => M.metal('geneva', [0.24, 0.235, 0.235], 0.24, { finish: 'bead', grain: 0.8 }), plateEdge: () => M.polished('plate_edge', TI_HI, 0.13),
  // thin-ply carbon (ply.mjs): `at` is the part's own origin, `tint` the dyed quartz plies of the red sector (put on after the render)
  ply: (name, at, light, tint) => M.forged(name, `${PLY.dir}/map_${PLY.view}.png`, PLY.tile, { direction: `${PLY.dir}/dir_${PLY.view}.png`, origin_px: [PLY.x0 - at[0], -(PLY.y0 - at[1] + PLY.tile)], coat: 0, dark: 0.006, light, rough: +(process.env.PLY_R || 0.36), aniso: +(process.env.PLY_A || 0.62), sparkle: 1, pv: { at, lo: 0.006, hi: light, tint } }),
  setting: () => M.brushed('setting_satin', TI, 0.27, { aniso: 0.7, grain: 0.8 }), lume: () => M.matte('lume', [0.80, 0.76, 0.64], 0.8),
  ruby: () => M.jewel('ruby', [0.50, 0.09, 0.25], 1.0, 8.4, [1, 0.19, 0.48]), glass: () => ({ kind: 'dielectric', name: 'crystal', color: [0, 0, 0], rough: 0.03, spec: 0.98 }),
};
// ---------------- the rail: a stepped bezel (ref_06), every facet leaning 25 to 35 degrees so it faces a softbox
export function railProfile(v) {
  const [ro, w] = v.rail, k = w / 22, p = [], add = (q, z, mat, sharp = false) => p.push([ro - q * k, z, mat, sharp]);
  add(22, -8, 2, true); add(22, -1.2, 1, true); for (let i = 1; i <= 7; i++) { const a = rad(90 - i * 60 / 7); add(22 - 2.4 * (1 - Math.sin(a)), -1.2 + 2.4 * Math.cos(a), 1, i === 7); }
  add(20.6, 0.95, 3, true); add(14.6, 3.9, 1, true); add(13.8, 4.3, 4, true); add(13.7, 2.2, 4, true); add(13.0, 2.2, 4, true); add(12.9, 6.6, 1, true); add(12.0, 7.1, 0, true);
  // the crown: satin, nearly flat inside and leaning 40 degrees at its outer edge, so a softbox lies on it as a soft band and slides round with the key; outside it, a step down, a polished lip and the wall
  for (let i = 1; i <= 16; i++) { const t = i / 16; add(12 - 8.6 * t, 7.1 + 8.6 * (0.10 * t - 0.94 * Math.pow(t, 2.3) / 2.3), i === 16 ? 2 : 0, i === 16); }
  add(3.3, 3.7, 1, true); add(1.4, 2.65, 1); add(0.7, 1.9, 1); add(0.2, 0.5, 1); add(0, -2, 2, true);
  add(0, -8, 2, true); return p;
}
export const rail = (v, at) => mesh('rail', at, 4, sweep(railProfile(v), -FAN, FAN, 660, 1, 2, 2.2), [m.rail(), m.railHi(), m.wall(), m.railSlope(), m.dark()]);
// ---------------- the chapter track: fired enamel with a meniscus at each border, held by a polished fillet on the inside
export function track(v, at, kind = 'satin') {
  const [K, R] = kind === 'satin' ? [m.satinK(), m.satinR()] : kind === 'enamel' ? [m.enamelK(), m.enamelR()] : [m.ply('ply_track', at, 0.30), kind === 'half' ? m.enamelR() : m.ply('ply_red', at, 0.85, [0.62, 0.035, 0.03])];
  const [ri, ro] = v.track, w = ro - ri, P = [[ri, -4, 1, true]];
  for (let i = 0; i <= 18; i++) { const t = i / 18, d = Math.min(t, 1 - t) * w, u = clamp(2.6 - d, 0, 2.6); P.push([ri + t * w, 0.3 + 3.0 * t + 1.5 * (Math.sqrt(2.6 * 2.6 - u * u) / 2.6), 0, i === 0 || i === 18]); }
  P.push([ro, -4, 1, true]); const s = (n, a, b, mt) => mesh(n, at, 0, sweep(P, a, b, Math.round((b - a) * 5), 0, 1, 1.2), [mt, m.wall()]);
  const F = [[ri - 2.6, -4, 1, true], [ri - 2.6, 1.6, 0, true], [ri - 1.7, 2.3, 0], [ri - 0.8, 2.3, 0], [ri, 1.6, 0, true], [ri, -4, 1, true]];
  return [s('track_black', -FAN, -0.05, K), s('track_red', 0.05, LIMIT - 0.1, R), s('track_after', LIMIT + 0.1, FAN, K), mesh('track_fillet', at, 0, sweep(F, -FAN, FAN, 500, 0, 1, 0), [m.railHi(), m.wall()])];
}
/** Where the build-up starts on every car's scale, near enough for the light it throws (0.9 of the shift point). */
export const BUILD = -6.2;
const lamp = (name, color) => ({ kind: 'emission', name, color, emit_strength: 7 });
/** The lamps and what stands round them, each lamp in a colour channel of its own: red the track up to the shift point, green the sector
 * up to the limiter, blue the sapphire's bevel, which carries the light of the setting. */
export function lamps(v, at) {
  const [ri, ro] = v.track, w = ro - ri, P = [[ri, -4, 1, true]]; for (let i = 0; i <= 18; i++) { const t = i / 18, d = Math.min(t, 1 - t) * w, u = clamp(2.6 - d, 0, 2.6); P.push([ri + t * w, 0.3 + 3.0 * t + 1.5 * (Math.sqrt(2.6 * 2.6 - u * u) / 2.6), 0, i === 0 || i === 18]); } P.push([ro, -4, 1, true]);
  const s = (n, a, b, mt) => mesh(n, at, 0, sweep(P, a, b, Math.round((b - a) * 5), 0, 1, 0.4), [mt, m.wall()]), dead = m.satinK(), [r0, r1, h] = v.lens, f = lensField(v), xw = r1 * Math.sin(rad(h)) + 2;
  const F = [[ri - 2.6, -4, 1, true], [ri - 2.6, 1.6, 0, true], [ri - 1.7, 2.3, 0], [ri - 0.8, 2.3, 0], [ri, 1.6, 0, true], [ri, -4, 1, true]];
  return [rail(v, at), s('lit_before', -FAN, BUILD - 0.05, dead), s('lit_shift', BUILD, -0.05, lamp('lamp_shift', [1, 0, 0])), s('lit_red', 0.05, LIMIT - 0.1, lamp('lamp_red', [0, 1, 0])), s('lit_after', LIMIT + 0.1, FAN, dead),
    mesh('track_fillet', at, 0, sweep(F, -FAN, FAN, 500, 0, 1, 0), [m.railHi(), m.wall()]), ...doubleBaton(v, at), limiterStop(v, at), lensSetting(v, at),
    mesh('lit_bevel', at, 14, zoned([-xw, -r1 - 1, xw, -r0 * Math.cos(rad(h)) + 1], 0.6, 0, (x, y) => { const d = f(x, y) - 7; return Math.min(d, 4.2 - d); }, [{ to: Infinity, h: (x, y) => 7 + (f(x, y) - 7) * 0.5, mat: 0 }], 0), [lamp('lamp_lens', [0, 0, 1])])];
}
/** The light of the double baton's two blocks of lume, and the metal round it. */
export const inlayLamp = (v, at) => doubleBaton(v, at, lamp('lamp_inlay', [1, 1, 1]));
/** Every flat face of a part that points along -y, cut across its length and bent by `arch(y)` px of height: smooth within itself, sharp at its
 * borders. A polisher's flat is never quite flat, and only so does its light run from bright to dark. */
export function bent(m, levels, arch) {
  const verts = [], faces = [], mats = [], clip = (P, keep, at) => { const o = []; P.forEach((p, i) => { const q = P[(i + 1) % P.length], a = keep(p), b = keep(q); if (a) o.push(p); if (a !== b) { const t = (at - p[1]) / (q[1] - p[1]); o.push([p[0] + (q[0] - p[0]) * t, at, p[2] + (q[2] - p[2]) * t]); } }); return o; };
  m.faces.forEach((f, fi) => { const P = f.map(i => m.verts[i]), idx = new Map(), vert = p => { const k = p.map(q => q.toFixed(4)).join(); let i = idx.get(k); if (i === undefined) { i = verts.length; verts.push([p[0], p[1], p[2] + arch(p[1])]); idx.set(k, i); } return i; };
    const ys = P.map(p => p[1]), lo = Math.min(...ys), hi = Math.max(...ys), cuts = [lo, ...levels.filter(l => l > lo + 1e-3 && l < hi - 1e-3).sort((a, b) => a - b), hi];
    if (cuts.length === 2) { faces.push(P.map(vert)); mats.push(m.mats[fi]); return; }
    for (let k = 0; k + 1 < cuts.length; k++) { const [a, b] = [cuts[k], cuts[k + 1]], q = clip(clip(P, p => p[1] >= a - 1e-9, a), p => p[1] <= b + 1e-9, b), i = [...new Set(q.map(vert))]; if (i.length >= 3) { faces.push(i); mats.push(m.mats[fi]); } } });
  return { verts, faces, mats, smooth: true };
}
/** `n` cuts between r0 and r1, and an arch `h` px high over them. */
const arched = (m, r0, r1, n, h) => bent(m, Array.from({ length: n - 1 }, (_, i) => -(r0 + (r1 - r0) * (i + 1) / n)), y => { const u = 2 * (-y - r0) / (r1 - r0) - 1; return -h * u * u; });
// ---------------- applied rose-gold batons: a roof, two long facets on one sharp ridge; cut square where it meets the track, one small facet at its inner end (ref_06)
/** What of a convex mesh lies under the plane z = a + b (-y), and the facet the cut leaves. */
export function cutUnder(m, a, b, mat) {
  const verts = m.verts.map(p => [...p]), faces = [], mats = [], cap = [], made = new Map(), over = p => p[2] - a + b * p[1]; // corners are shared within a flat only, as arched() leaves them
  m.faces.forEach((f, k) => { const Q = []; f.forEach((p, i) => { const q = f[(i + 1) % f.length], P = m.verts[p], R = m.verts[q], u = over(P), t = over(R); if (u <= 0) Q.push(p); if ((u <= 0) !== (t <= 0)) { const key = p < q ? `${p},${q}` : `${q},${p}`; if (!made.has(key)) { const c = u / (u - t); made.set(key, verts.length); verts.push([0, 1, 2].map(n => P[n] + (R[n] - P[n]) * c)); } Q.push(made.get(key)); cap.push(verts[made.get(key)]); } }); if (Q.length > 2) { faces.push(Q); mats.push(m.mats[k]); } });
  const c = [0, 1].map(n => cap.reduce((t, p) => t + p[n], 0) / Math.max(1, cap.length)), at = p => Math.atan2(c[1] - p[1], p[0] - c[0]), ring = cap.sort((p, q) => at(p) - at(q)).filter((p, n, l) => Math.hypot(p[0] - l[(n + 1) % l.length][0], p[1] - l[(n + 1) % l.length][1]) > 1e-3);
  if (ring.length > 2) { const n = verts.length; verts.push(...ring.map(p => [...p])); faces.push(ring.map((_, i) => n + i)); mats.push(mat); }
  return { verts, faces, mats, smooth: m.smooth };
}
export function roofBar(r0, r1, w, wall, h, hip) {
  const a = w / 2, verts = [], faces = [], mats = [], tri = (mt, ...p) => { const b = verts.length; verts.push(...p); faces.push(p.map((_, i) => b + i)); mats.push(mt); };
  const A = [-a, -r0], B = [a, -r0], C = [a, -r1], D = [-a, -r1], z = (p, q) => [p[0], p[1], q], E = [0, -(r0 + hip), h], F = [0, -(r1 - hip), h];
  tri(0, z(A, wall), E, F, z(D, wall)); tri(0, z(B, wall), z(C, wall), F, E); tri(1, z(A, wall), z(B, wall), E); tri(1, z(D, wall), F, z(C, wall));
  for (const [p, q] of [[A, B], [B, C], [C, D], [D, A]]) tri(2, z(p, 0), z(q, 0), z(q, wall), z(p, wall)); tri(2, z(D, 0), z(C, 0), z(B, 0), z(A, 0));
  return { verts, faces, mats, smooth: false };
}
const goldBar = (r0, r1, w, wall, bow = +(process.env.ARCH || 3.4)) => { const h = wall + w * 0.27, deep = w * +(process.env.HIP || 0.30), t = Math.tan(rad(+(process.env.HIPT || 40))), rise = bow * (r1 - r0) / 28, u = 2 * deep / (r1 - r0) - 1, top = h - rise * u * u; return cutUnder(arched(roofBar(r0, r1, w, wall, h, 1e-3), r0, r1, 28, rise), top - t * (r0 + deep), t, 1); };
export const baton = v => goldBar(v.baton[0], v.baton[1], v.baton[2], 3.0);
export const batonMats = () => [m.rose(), m.roseHi(), m.wall()];
export function rrect(cx, cy, w, h, r, seg = 8) { const o = []; for (const [sx, sy, a0] of [[1, 1, 0], [-1, 1, 90], [-1, -1, 180], [1, -1, 270]]) for (let i = 0; i <= seg; i++) { const a = rad(a0 + 90 * i / seg); o.push([cx + sx * (w / 2 - r) + r * Math.cos(a), cy + sy * (h / 2 - r) + r * Math.sin(a)]); } return o; }
/** The double baton of reference 06: two pitched bars, each with a block of lume over the outer 0.3 of its length. The block is the
 * dash's one flash: dark until the limiter. */
// A dark line one px wide parts the lume from the gold. On the photo these two bars are all but flat, and the lume lies no higher than the gold's edge: a block that
// stands over it is mirrored in the gold.
const LUME = 9, SEAM = 1, FLAT = +(process.env.FLAT || 1.2), LOW = +(process.env.LOW || 2.4);
export function doubleBaton(v, at, block = m.lumeOff()) {
  const [w, gap] = v.dbl, off = (w + gap) / 2, r0 = v.baton[0], r1 = v.baton[1] + 2, out = [];
  for (const sg of [-1, 1]) { out.push(mesh(`double_${sg}`, at, 1, moved(goldBar(r0, r1 - LUME, w, 3.6, FLAT), [sg * off, 0]), batonMats()));
    out.push(extrude(`inlay_${sg}`, rrect(sg * off, -(r1 - (LUME - SEAM) / 2), w, LUME - SEAM, 1.0, 4), 1, LOW, 0.5, block, at)); }
  return out;
}
/** The counter that keeps the last five shifts: a turned black floor in a slim titanium rim, as a chronograph's sub-dial stands. */
export function counter(v) {
  const p = [[60, -6, 2, true], [60, 1.4, 1, true], [58.7, 2.9, 0, true], [56.4, 3.3, 1, true], [54.8, 2.3, 1, true], [54.3, 0.4, 2, true], [54.3, -2.6, 3, true], [30, -2.8, 3, false], [0, -2.9, 3, false]];
  return lathe('counter', v.count, 0, p, [m.rail(), m.railHi(), m.wall(), M.spun('counter_floor', [0.150, 0.148, 0.145], 0.30, { aniso: 0.92, grain: 1.0 })]);
}
export const limiterStop = (v, at) => mesh('limiter_stop', at, 1, turned(facetBar(v.track[0] - 5, v.track[1] + 1.5, 4.6, 7, 7.8, 1.4, 1.6), LIMIT), [m.steel(), m.steelHi(), m.wall()]);
// ---------------- screws: a slightly crowned polished head in a dark well, a milled slot (ref_03)
export function screw(name, at, z, r, ang, mt, h = 3) {
  const c = Math.max(0.8, r * 0.16), head = [[r, 0, 1, true], [r, h - c * 0.6, 1, true], [r - c, h, 0, true], [r * 0.5, h + 0.16, 0], [0, h + 0.22, 0]];
  return [lathe(`${name}_well`, at, z - 0.2, [[r + 1.3, 0.05, 0, true], [r + 1.2, 0.3, 0, true], [r - 0.2, 0.3, 0, false]], [m.recess()]), lathe(`${name}_head`, at, z, head, [mt, mt]),
    extrude(`${name}_slot`, rrect(0, 0, 2 * r - 0.4, Math.max(1.2, r * 0.22), 0.3, 2), z + h + 0.22, 0.1, 0, m.recess(), at, ang)];
}
// ---------------- the movement (cockpit), anchor-relative unless said
export const MECH = { plate: 548, open: 487.5, col: [-300, 190, 34], scr: [300, 196], pivL: [-238, 173], rim: 480, root: 471, ring: 410, pitch: 2, wheelZ: -5, jaw: 16.9, nose: [13, 509], bar: [221, 256, 392], bottom: 239.2, lobes: [[374, 228, 14], [212, 230, 14]], hump: [0, 217, 26], foot: [222, 135, 6.2], pins: [444, 2.58] };
const PIV = 640, pp = (r, d) => { const q = polar(r, d); return [q[0], q[1] + PIV]; };
export function plateField(x, y) {
  const rr = Math.hypot(x, y - PIV), [cx, cy, cr] = MECH.col, [sx, sy] = MECH.scr;
  let o = smax(MECH.plate - rr, cr + 13 - Math.hypot(x - cx, y - cy), 20); o = smax(o, 25 - Math.hypot(x - sx, y - sy), 18); o = smax(o, 11.5 - Math.hypot(Math.abs(x) - MECH.foot[0], y - MECH.foot[1]), 14); o = smin(o, MECH.bottom - y, 6); return Math.min(o, rr - MECH.open);
}
export function mainPlate(kind) {
  // Cotes de Geneve: straight ribs 15 px apart, each a shallow roll, cut at 30 degrees
  const W = 17, c30 = Math.cos(rad(-30)), s30 = Math.sin(rad(-30)), wave = (x, y) => { const u = (x * c30 + y * s30) / W, f = u - Math.floor(u); return 0.17 * W / 4 * (1 - (2 * f - 1) * (2 * f - 1)); };
  const z = chamfered(0, 3.2, 0.55, 0, 1); if (kind === 'geneva') z[1].h = (x, y, d) => (wave(x, y) - 0.4) * ease(3.2, 4.6, d);
  return mesh('main_plate', [0, 0], 0, zoned([-374, 86, 374, 241], 0.5, -26, plateField, z, 2), [kind === 'ply' ? m.ply('ply_plate', [0, 0], +(process.env.PLY_L || 0.30)) : kind === 'carbon' ? m.carbon() : m.geneva(), m.plateEdge(), m.wall()]);
}
/** How far the floor runs under the edge of the main plate's opening (radius, px). */
const FLOOR_R = 493;
/** The movement's floor under the wheel, seen only in the gaps of its teeth: plain and dark, so each tooth stands out. */
export const floor = () => [mesh('floor', [0, 0], -24, (() => { const n = 48, a = deg(Math.acos((PIV - 241) / FLOOR_R)), verts = Array.from({ length: n + 1 }, (_, i) => [...pp(FLOOR_R, -a + 2 * a * i / n), 0]); return { verts, faces: [verts.map((_, i) => i)], mats: [0], smooth: false }; })(), [m.floor()])];
/** A stroke through points [x, y, half width], smooth along its length (Catmull-Rom), as a distance field. */
export function stroke(P, n = 14) {
  const S = []; for (let i = 0; i + 1 < P.length; i++) { const p = [P[Math.max(0, i - 1)], P[i], P[i + 1], P[Math.min(P.length - 1, i + 2)]]; for (let k = 0; k < n; k++) { const t = k / n; S.push([0, 1, 2].map(c => 0.5 * (2 * p[1][c] + (p[2][c] - p[0][c]) * t + (2 * p[0][c] - 5 * p[1][c] + 4 * p[2][c] - p[3][c]) * t * t + (3 * p[1][c] - p[0][c] - 3 * p[2][c] + p[3][c]) * t * t * t))); } } S.push(P[P.length - 1]);
  return (x, y) => { let b = -1e9; for (let i = 0; i + 1 < S.length; i++) { const a = S[i], c = S[i + 1], ex = c[0] - a[0], ey = c[1] - a[1], t = clamp(((x - a[0]) * ex + (y - a[1]) * ey) / (ex * ex + ey * ey), 0, 1), v = a[2] + (c[2] - a[2]) * t - Math.hypot(x - a[0] - ex * t, y - a[1] - ey * t); if (v > b) b = v; } return b; };
}
/** A clamp arm in its closed pose, with its pivot: one curved piece, broadest at the nose, which stands square on the rim (photos 03, 12). */
export function lever(side) {
  const sg = side === 'l' ? -1 : 1, piv = side === 'l' ? MECH.pivL : MECH.scr, [cx, cy] = MECH.col, dl = Math.hypot(piv[0] - cx, piv[1] - cy), beak = [cx + (piv[0] - cx) / dl * 27.5, cy + (piv[1] - cy) / dl * 27.5];
  const j = (r, d) => pp(r, sg * (MECH.jaw + d)), J0 = j(MECH.rim + 12, 0), J1 = j(MECH.rim + 24, 0.55), J2 = j(MECH.rim + 33, 2.6);
  const S = side === 'l' ? stroke([[beak[0], beak[1], 1.8], [(beak[0] + piv[0]) / 2, (beak[1] + piv[1]) / 2, 5.5], [piv[0], piv[1], 9.5], [-207, 156, 10.4], [J2[0], J2[1], 11.4], [J1[0], J1[1], 12.4], [J0[0], J0[1], 12.4]])
    : smax2(stroke([[piv[0], piv[1], 10.5], [270, 173, 10.6], [232, 155, 10.6], [199, 148, 10.8], [J2[0], J2[1], 11.4], [J1[0], J1[1], 12.4], [J0[0], J0[1], 12.4]]), stroke([[piv[0], piv[1], 10], [289, 212, 9.4], [268, 236, 8.8]]), 6);
  const f = (x, y) => { const rr = Math.hypot(x, y - PIV), th = sg * deg(Math.atan2(x, PIV - y)); let d = smax(S(x, y), (side === 'l' ? 16 : 17.5) - Math.hypot(x - piv[0], y - piv[1]), 9);
    const nose = smin(smin(MECH.nose[0] - Math.abs(th - MECH.jaw) * rad(1) * rr, MECH.nose[1] - rr, 9), 60, 1); d = smax(d, nose, 5); return Math.min(d, rr - MECH.rim - 0.4, side === 'r' ? 246 - y : 1e9); };
  const b = side === 'l' ? [-286, 126, -122, 200] : [122, 126, 328, 247];
  return { mesh: moved(zoned(b, 0.4, -4, f, process.env.ARM ? bevel(11.5, ...process.env.ARM.split(',').map(Number)) : crowned(11.5, 2.8, 0.2, 4), 2), [-piv[0], -piv[1]]), piv }; // a flat face and a broad polished edge (photo 12), no cushion
}
/** A flat face `top` high up to a sharp corner, then one bevel of width `c`, or two: the inner one `c` wide at `s`, the outer one `c2` wide at `s2`. */
export const bevel = (top, c, s, c2 = 0, s2 = 0) => c2 ? [{ to: c2, h: (x, y, d) => top - c * s - (c2 - d) * s2, mat: 1 }, { to: c2 + c, h: (x, y, d) => top - (c2 + c - d) * s, mat: 1 }, { to: Infinity, h: () => top, mat: 0 }] : chamfered(top, c, s);
const smax2 = (a, b, k) => (x, y) => smax(a(x, y), b(x, y), k);
/** The blade spring that shuts an arm: an eye under its screw, then a polished blade that lies on the arm's back above the nose. Its origin is the screw. */
export function blade(side) {
  const sg = side === 'l' ? -1 : 1, [fx, fy, fr] = MECH.foot, F = [sg * fx, fy], T = pp(MECH.nose[1] + 1.6, sg * (MECH.jaw + 2.1)), Q = pp(MECH.nose[1] + 9.5, sg * (MECH.jaw + 4.4)), S = stroke([[F[0], F[1], 2.6], [F[0] - sg * 14, F[1] - 3.4, 2.0], [Q[0], Q[1], 1.75], [T[0], T[1], 1.5]], 18);
  const f = (x, y) => smax(S(x, y), fr - Math.hypot(x - F[0], y - F[1]), 5), b = [Math.min(F[0], T[0]) - 9, Math.min(F[1], Q[1]) - 10, Math.max(F[0], T[0]) + 9, Math.max(F[1], T[1]) + 9];
  return { mesh: moved(zoned(b, 0.3, 3, f, [{ to: 1.9, h: (x, y, d) => 8.5 - (1.9 - d) * 0.6, mat: 0 }, { to: Infinity, h: () => 8.5, mat: 0 }], 1), [-F[0], -F[1]]), foot: F };
}
export const bladeParts = side => { const q = blade(side); return [mesh(`blade_${side}`, q.foot, 0, q.mesh, [m.steelHi(), m.wall()]), ...screw(`blade_screw_${side}`, q.foot, 8.6, 4.4, side === 'l' ? -35 : 50, m.blued(), 1.8)]; };
export function leverParts(open) { const out = []; for (const s of ['l', 'r']) { const l = lever(s); out.push(mesh(`lever_${s}`, l.piv, 0, l.mesh, [m.arm(), m.steelHi(), m.wall()], (s === 'l' ? -1 : 1) * open[s]), ...screw(`lever_screw_${s}`, l.piv, 11.6, 9.0, s === 'l' ? 28 : -18, m.blued(), 3), ...bladeParts(s)); } return out; }
export function columnWheel() {
  const r = MECH.col[2], n = 14, p = 360 / n, rat = []; for (let i = 0; i < n; i++) rat.push(polar(r, i * p), polar(r - 0.8, (i + 0.14) * p), polar(r - 6.2, (i + 0.84) * p), polar(r - 6.2, (i + 0.93) * p));
  const cf = (x, y) => { const rr = Math.hypot(x, y), th = deg(Math.atan2(x, -y)), a = 360 / 7, dt = th - Math.round(th / a) * a; return smin(Math.min(25.4 - rr, rr - 12.6), (14.0 - Math.abs(dt)) * rad(1) * rr, 2.5); };
  return [mesh('ratchet', [0, 0], 0, zoned([-35, -35, 35, 35], 0.35, 1, polyField(rat), chamfered(5, 1.2), 2), [m.steelSpun(), m.steelHi(), m.wall()]), mesh('columns', [0, 0], 0, zoned([-27, -27, 27, 27], 0.35, 5, cf, crowned(16, 1.7, 0.5, 5), 2), [m.steelSpun(), m.steelHi(), m.wall()]), ...screw('column_screw', [0, 0], 9.5, 9.4, 24, m.blued(), 3.4)];
}
/** The split-seconds wheel from above, pivot-relative: one broad flat ring, turned, polished bevels on both rims, its V teeth cut into it. `teeth` false gives the ring alone. */
export function splitWheel(span, teeth = true) {
  // a tooth as the photos have it: half a pitch wide, a little narrower at its rounded top, a fillet at its foot
  const { rim, root, ring, pitch } = MECH, W0 = 5.3, W1 = 3.9, sl = (W0 - W1) / (rim - root), nl = Math.hypot(1, sl);
  const f = (x, y) => { const rr = Math.hypot(x, y); let o = root - rr; if (teeth && rr > root - 6) { const th = deg(Math.atan2(x, -y)), u = Math.abs(th - Math.round(th / pitch) * pitch) * rad(1) * rr; o = smax(o, smin(rim - rr, (W0 - (rr - root) * sl - u) / nl, 2.6), 2.2); } return Math.min(o, rr - ring); };
  const c = Math.sin(rad(span)), b = [-rim * c, -rim - 1, rim * c, -ring * Math.cos(rad(span))];
  // the land lies a hair under a narrow outer band, as turned on the lathe: one fine line of light all round
  const z = [{ to: 0.9, h: (x, y, d) => 2.6 - (0.9 - d) * 0.6, mat: 1 }, { to: 6.5, h: () => 2.6, mat: 0 }, { to: 7.3, h: (x, y, d) => 2.6 - (d - 6.5) * 0.9, mat: 1 }, { to: Infinity, h: () => 1.88, mat: 0 }];
  return [mesh('wheel_body', [0, 0], MECH.wheelZ, zoned(b, 0.4, -6, f, z, 2), [m.wheel(), m.wheelHi(), m.wall()])];
}
/** What the wheel carries once in `every` degrees: two steel pins in polished sinks (photo 03). */
const BOWL = (process.env.BOWL || '36,20').split(',').map(Number);
export function wheelPins() {
  const [r, half] = MECH.pins, out = [];
  for (const [i, sg] of [-1, 1].entries()) { const [x, y] = polar(r, sg * half), z = MECH.wheelZ + 1.9;
    if (process.env.SINK) { const q = JSON.parse(process.env.SINK), S = (n, r) => M.polished(n, STEEL_HI, r); out.push(lathe(`sink${i}`, [x, y], z, q.sink, [S('sink_wall', q.wall ?? .40), S('sink_floor', q.floor ?? .35), m.recess()]), lathe(`pin${i}`, [x, y], z, q.pin, [S('pin_top', q.top ?? .30), S('pin_edge', q.edge ?? .2)])); continue; }
    out.push(lathe(`sink${i}`, [x, y], z, process.env.PIN2 ? [[14.6, 0.05, 0, true], [14.3, 0.1, 0, true], [12.3, -1.2, 1, true], [7.3, -1.2, 0, true], [7.2, -2.6, 0, false]] : [[14.6, 0.05, 0, true], [14.1, 0.1, 0, true], [13.5, -1.5, 1, true], [7.3, -1.5, 0, true], [7.2, -2.6, 0, false]], [m.steelHi(), m.wheel()]),
      lathe(`pin${i}`, [x, y], z - 2.6, process.env.PIN2 ? [[6.5, 0, 1, true], [6.5, 2.6, 1, true], ...[0, 1, 2, 3, 4, 5].map(k => { const q = 5.4 * (1 - k / 5); return [q, 3.2 + +process.env.PIN2 * (1 - (q / 5.4) ** 2), 0, k === 0]; })] : [[6.5, 0, 1, true], [6.5, 2.6, 1, true], [5.2, 3.3, 0, true], [0, 3.3, 0, false]], [m.pinTop(), process.env.PIN2 ? M.polished('pin_edge', STEEL_HI, 0.28) : m.steelHi()])); }
  return out;
}
export function ruby() {
  const cup = [[14.6, 0, 1, true], [14.6, 2.6, 1, true], [14.0, 3.2, 0, true], [12.7, 3.2, 1, true]], N = 8; { let h = 3.2; for (let i = 1; i <= N; i++) { h -= (12.7 - 7.7) / N * Math.tan(rad(BOWL[0] + (BOWL[1] - BOWL[0]) * (i - .5) / N)); cup.push([12.7 - (12.7 - 7.7) * i / N, h, 1, i === N]); } cup.push([7.6, h - 0.8, 2, false]); }
  const top = cup[cup.length - 2][1], R = [[7.3, 0], [7.3, 0.8], [6.7, 1.3], [5.4, 1.3], [4.5, 0.6], [3.4, 0.1], [2.2, -0.1], [2.2, -1.2]].map(([r, h], i) => [r, top + h, i === 0 || i === 7 ? 1 : 0, i !== 4 && i !== 5]);
  const out = [lathe('chaton', [0, 0], 2.6, cup, [m.rose(), m.bowl(), m.recess()]), process.env.STONE ? lathe('ruby', [0, 0], 2.6, (process.env.STONEP ? JSON.parse(process.env.STONEP) : [[7.3, 0, 1], [7.3, .8, 0], [6.8, 1.3, 0], [5.5, 1.35, 2], [4.5, .5, 2], [3.3, 0, 2], [2.2, -.15, 1], [2.2, -1.2, 1]]).map(([r, h, k], i) => [r, top + h, k, i < 4 || i === 6]), [M.jewel('ruby', [.50, .09, .25], +process.env.STONE, 8.4, [1, .19, .48]), m.recess(), M.jewel('ruby_deep', [.15, .010, .05], .6 * +process.env.STONE, 8.4, [.34, .03, .12])]) : lathe('ruby', [0, 0], 2.6, R, [m.ruby(), m.recess()]), /* a flat ring with an oil sink, and the polished end of the staff in its hole (photos 03, 12) */ lathe('staff', [0, 0], 2.6, [[1.8, top - 1.4, 0, true], [1.8, top + 0.3, 0, true], [1.3, top + 0.8, 0, false], [0, top + 1.0, 0, false]], [m.steelHi()])];
  for (let k = 0; k < 3; k++) out.push(...screw(`ruby_screw${k}`, polar(17.2, 180 + 120 * k), 2.8, 4.0, 40 + 70 * k, m.blued(), 2.2)); return out;
}
// ---------------- the top layer: the sapphire in its setting, the movement bar, the hands
export function lensField(v) { const [r0, r1, h] = v.lens; return (x, y) => { const rr = Math.hypot(x, y), th = deg(Math.atan2(x, -y)); return smin(Math.min(rr - r0, r1 - rr), (h - Math.abs(th)) * rad(1) * rr, 14); }; }
export function lensSetting(v, at) {
  const W = 14, [r0, r1, h] = v.lens, f = lensField(v), g = (x, y) => { const i = f(x, y); return Math.min(i + W / 2, W / 2 - i); }, xw = (r1 + 8) * Math.sin(rad(h)) + 9, b = [-xw, -r1 - 9, xw, -(r0 - 9) * Math.cos(rad(h)) + 2];
  // a picture frame: one satin land that stands highest at the crystal and leans outwards, so each side is one face with one light on it, between two polished lips
  const inner = (x, y) => f(x, y) > 0, Z = [{ to: 1.8, h: (x, y, d) => (inner(x, y) ? 4.4 : 2.4) - (1.8 - d) * 0.6, mat: 1 }, { to: 2.3, h: (x, y) => inner(x, y) ? 3.4 : 1.4, mat: 3 }, { to: Infinity, h: (x, y) => { const q = W / 2 - f(x, y) - 2.3; return 6.8 - 0.34 * q - 0.012 * q * q; }, mat: 0 }];
  return mesh('lens_setting', at, 14, zoned(b, 0.4, -2, g, Z, 2), [m.setting(), m.railHi(), m.wall(), m.dark()]);
}
/** The sapphire: black, so only what it reflects is seen; a 6 px polished bevel round a flat face. */
export function crystal(v, at) { const [r0, r1, h] = v.lens, f = lensField(v), xw = r1 * Math.sin(rad(h)) + 2; return mesh('crystal', at, 14, zoned([-xw, -r1 - 1, xw, -r0 * Math.cos(rad(h)) + 1], 0.8, 0, (x, y) => f(x, y) - 6, [{ to: 6, h: (x, y, d) => 9.5 - (6 - d) * 0.5, mat: 0 }, { to: Infinity, h: () => 9.5, mat: 0 }], 0), [m.glass()]); }
export function bridgeField(x, y) {
  const [y0, y1, hx] = MECH.bar, r = 6.5, cy = (y0 + y1) / 2 + 1, hh = (y1 - y0) / 2 - 1; const qx = Math.abs(x) - (hx - r), qy = Math.abs(y - cy) - (hh - r); let f = r - Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) - Math.min(Math.max(qx, qy), 0);
  for (const [sx, sy, sr] of MECH.lobes) f = smax(f, sr - Math.hypot(Math.abs(x) - sx, y - sy), 16); const [hx0, hy, hr] = MECH.hump; return smax(f, hr - Math.hypot(x - hx0, y - hy), 40);
}
export function bar() {
  const [y0, , hx] = MECH.bar, out = [mesh('bar', [0, 0], 14, zoned([-hx - 1, y0 - 34, hx + 1, 257], 0.45, 0, bridgeField, crowned(9, 2.6, 0.2, 5), 2), [m.bridge(), m.railHi(), m.wall()])];
  for (const [i, [sx, sy]] of MECH.lobes.entries()) for (const sg of [-1, 1]) out.push(...screw(`bar_screw${i}${sg}`, [sg * sx, sy], 23.4, 6.2, [20, 75, -30, 50][i * 2 + (sg + 1) / 2], m.blued(), 1.6)); for (const q of ruby()) out.push({ ...q, at: [q.at[0] + MECH.hump[0], q.at[1] + MECH.hump[1]], z: q.z + 20.6 }); return out;
}
/** A polygon with every edge moved `d` px inwards (outwards when negative), its corners kept sharp. */
export function inset(P, d) {
  const n = P.length, at = i => P[(i + n) % n]; let A = 0; for (let i = 0; i < n; i++) A += at(i)[0] * at(i + 1)[1] - at(i + 1)[0] * at(i)[1]; if (A < 0) d = -d;
  const N = i => { const [a, b] = [at(i), at(i + 1)], x = b[0] - a[0], y = b[1] - a[1], l = Math.hypot(x, y); return [-y / l, x / l]; };
  return P.map((p, i) => { const a = N(i - 1), b = N(i), k = d / Math.max(0.02, 1 + a[0] * b[0] + a[1] * b[1]); return [p[0] + k * (a[0] + b[0]), p[1] + k * (a[1] + b[1])]; });
}
/** The main hand: a rose-gold lance, a polished bevel all round, a satin land and the lume in its slot. Upright, pivot-relative. */
export function lance(v) {
  const b0 = 0.66 * v.tip, b1 = 0.9 * v.tip, w0 = 5.2, w1 = 11, P = [[-w0, -v.root], [-w0, -b0], [-w1, -b1], [0, -v.tip], [w1, -b1], [w0, -b0], [w0, -v.root]];
  const I = [[-1.5, -(b0 + 14)], [-6.4, -(b1 - 1)], [0, -(v.tip - 21)], [6.4, -(b1 - 1)], [1.5, -(b0 + 14)]], fo = polyField(P), fi = polyField(I);
  // facets drawn as planes, so a bevel is one unbroken line of light from root to tip
  const TOP = 6, B = 1.9, K = 0.7, verts = [], faces = [], mats = [], ring = (p, z) => { const a = verts.length; for (const q of p) verts.push([q[0], q[1], z]); return a; }, band = (a, b, n, mt) => { for (let i = 0; i < n; i++) { const j = (i + 1) % n; faces.push([a + i, a + j, b + j, b + i]); mats.push(mt); } };
  const foot = ring(P, 0), edge = ring(P, TOP - 0.6 * B), rim = ring(inset(P, B), TOP), lip = ring(inset(I, -K), TOP), sill = ring(I, TOP - 0.8 * K), well = ring(I, 4);
  band(foot, edge, 7, 2); band(edge, rim, 7, 1); band(lip, sill, 5, 1); band(sill, well, 5, 2);
  for (const q of [[rim, rim + 1, lip, lip + 4, rim + 5, rim + 6], [rim + 1, rim + 2, lip + 1, lip], [rim + 2, rim + 3, lip + 2, lip + 1], [rim + 3, rim + 4, lip + 3, lip + 2], [rim + 4, rim + 5, lip + 4, lip + 3]]) { faces.push(q); mats.push(0); }
  void fo; void fi; return { body: arched({ verts, faces, mats, smooth: false }, v.root, v.tip, 36, 9), lume: I, P };
}
export function mainHand(v, at, a) { const l = lance(v); return [mesh('hand', at, 20, l.body, [m.rose(), m.roseHi(), m.wall()], a), mesh('hand_lume', at, 20, arched({ verts: l.lume.map(([x, y]) => [x, y, 4.6]), faces: [[0, 1, 2, 3, 4]], mats: [0], smooth: false }, v.root, v.tip, 36, 9), [m.lume()], a)]; }
/** The split hand: blued steel, two facets meeting on a ridge. */
export function splitHand(v, at, a) {
  const r0 = v.root, r1 = v.tip - 11, /* the gold point ahead of it does the reading */ w0 = 2.9, w1 = 2.3, wt = 0.6, rs = [r0, r0 + (r1 - r0) * 0.55, r1 - 26, r1], ws = [w0, w1, w1 * 0.8, wt], V3 = [], F = [], Mt = [];
  for (let i = 0; i < rs.length; i++) V3.push([-ws[i], -rs[i], 0], [-ws[i], -rs[i], 1.2], [0, -rs[i], 1.2 + ws[i] * 0.55], [ws[i], -rs[i], 1.2], [ws[i], -rs[i], 0]);
  for (let i = 0; i + 1 < rs.length; i++) for (let k = 0; k < 4; k++) { F.push([i * 5 + k, i * 5 + k + 1, (i + 1) * 5 + k + 1, (i + 1) * 5 + k]); Mt.push(k === 0 || k === 3 ? 1 : 0); }
  return [mesh('split_hand', at, 27, arched({ verts: V3, faces: F, mats: Mt, smooth: false }, r0, r1, 36, 9), [m.bluedHi(), m.wall()], a)];
}
/** The housing in the car's opening (housing4.mjs): the black glass follows the fan 12 px outside the rail and its cut ends and closes under the bridge. Its edge is one chamfer of 3 px, outside that line. */
export const CASE = { air: 12, bottom: 252, chamfer: 3, corner: 12, blend: 60 };
export function caseField(x, y) { const v = V.cockpit, R = v.rail[0] + CASE.air, s = Math.sin(rad(FAN)), c = Math.cos(rad(FAN)), px = Math.abs(x), py = v.piv - y, a = R - Math.hypot(px, py), b = s * py - c * px + CASE.air + 6.5, r = CASE.corner, k = CASE.blend, e = a < r && b < r ? r - Math.hypot(r - a, r - b) : Math.min(a, b), f = CASE.bottom - y, q = Math.max(k - Math.abs(e - f), 0) / k; return Math.min(e, f) - q * q * k * .25 + CASE.chamfer; }
/** The line `d` px inside the case's outer edge, `n` points evenly spaced, clockwise from the top. */
export function caseLine(d, n) { const C = [0, 60], hit = t => { const [sx, sy] = [Math.sin(t), -Math.cos(t)]; let a = 0, b = 900; for (let i = 0; i < 40; i++) { const m = (a + b) / 2; caseField(C[0] + m * sx, C[1] + m * sy) > d ? a = m : b = m; } return [C[0] + a * sx, C[1] + a * sy]; }, M0 = 40000, P = Array.from({ length: M0 + 1 }, (_, i) => hit(2 * Math.PI * i / M0)), S = [0]; for (let i = 1; i <= M0; i++) S.push(S[i - 1] + Math.hypot(P[i][0] - P[i - 1][0], P[i][1] - P[i - 1][1])); const out = []; let j = 0; for (let i = 0; i < n; i++) { const w = S[M0] * i / n; while (S[j + 1] < w) j++; const t = (w - S[j]) / (S[j + 1] - S[j] || 1); out.push([P[j][0] + (P[j + 1][0] - P[j][0]) * t, P[j][1] + (P[j + 1][1] - P[j][1]) * t]); } return out; }
export function caseRim(slope = +(process.env.RIM_S || .55), mats) { const n = 3200, c = CASE.chamfer, O = caseLine(0, n), I = inset(O, c), J = inset(O, 14), verts = [], faces = [], mat = [], ring = (P, z) => { const b = verts.length; for (const [x, y] of P) verts.push([x, y, z]); return b; }, band = (a, b, m0) => { for (let i = 0; i < n; i++) { const k = (i + 1) % n; faces.push([a + i, b + i, b + k, a + k]); mat.push(m0); } };
  band(ring(O, 4 - c * slope), ring(I, 4), 1); band(ring(I, 4), ring(J, 4), 0); return mesh('case_rim', [0, 0], 0, { verts, faces, mats: mat, smooth: true }, mats || [M.enamel('case_glass', [0.0035, 0.0035, 0.004], 0.10, { coat_rough: 0.05, sss: 0 }), M.polished('case_edge', TI, +(process.env.RIM_R || .30)), m.wall()]); }
