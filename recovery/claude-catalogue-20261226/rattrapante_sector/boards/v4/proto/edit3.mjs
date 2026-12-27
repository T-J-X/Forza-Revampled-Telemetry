import fs from 'node:fs';
let s = fs.readFileSync('lib.mjs', 'utf8');
const cut = (a, b, t) => { const i = s.indexOf(a), j = s.indexOf(b, i); if (i < 0 || j < 0) throw new Error('cut ' + a.slice(0, 50)); s = s.slice(0, i) + t + s.slice(j); };
const rep = (a, b) => { if (s.split(a).length !== 2) throw new Error('rep ' + a.slice(0, 60)); s = s.replace(a, () => b); };
cut('export function heroRig(', '/** Renders a scene:', `/** A light list relative to the key's azimuth: [name, d az, el, dist, w, h, power, colour, strip] in spans. */
export const RIGS = {
  // few sources with dark between them: a bright window on the key's side, an overhead sheet that every flat mirrors, two thin strips opposite
  window: [['key', 0, 38, 2.2, .35, .35, 1.6, [1, .97, .92]], ['window', 8, 33, 1.6, .7, .7, .55, [1, .985, .96]], ['sky', 20, 74, 1.4, 1.1, 1.1, .30, [1, .99, .97]], ['rim', 180, 26, 1.8, 1.4, .12, .30, [.85, .93, 1], 1], ['kick', 95, 28, 1.8, 1.0, .12, .25, [1, .9, .8], 1], ['low', -100, 30, 1.8, .3, .3, .15, [.95, .97, 1]]],
  dark: [['key', 0, 38, 2.2, .35, .35, 1.6, [1, .97, .92]], ['window', 6, 32, 1.6, .42, .42, .42, [1, .985, .96]], ['sky', 24, 76, 1.4, .9, .9, .16, [1, .99, .97]], ['rim', 180, 26, 1.8, 1.4, .07, .22, [.85, .93, 1], 1], ['kick', 95, 28, 1.8, .8, .07, .18, [1, .9, .8], 1]],
  pair: [['key', 0, 38, 2.2, .35, .35, 1.6, [1, .97, .92]], ['window', 4, 32, 1.6, .5, .5, .48, [1, .985, .96]], ['window2', 92, 30, 1.7, .32, .32, .22, [.92, .96, 1]], ['sky', 20, 74, 1.4, 1.1, 1.1, .24, [1, .99, .97]], ['rim', 180, 26, 1.8, 1.4, .10, .28, [.85, .93, 1], 1], ['low', -120, 28, 1.8, .24, .24, .12, [1, .92, .84]]],
  soft: [['key', 0, 38, 2.2, .35, .35, 1.0, [1, .97, .92]], ['window', 8, 36, 1.5, 1.0, .5, .60, [1, .985, .96], 1], ['sky', 30, 72, 1.3, .8, .8, .26, [1, .99, .97]], ['rim', 180, 22, 1.8, 1.4, .16, .40, [.85, .93, 1], 1], ['kick', 95, 28, 1.8, 1.0, .16, .30, [1, .9, .8], 1]],
};
export function heroRig(span, az, t, o = {}) {
  const s = Math.max(100, span), L = RIGS[o.rig ?? 'window'].map(([name, da, el, dist, w, h, power, color, strip]) => ({ name, az: az + da, el, dist: dist * s, size: [w * s, h * s], power: power * ((o.gain || {})[name] ?? 1), color, strip: !!strip }));
  return { lights: L.map(l => lightJson(l, t, 0)), hdri: o.hdri ?? 0.05, hdri_rot: rad(az), exposure: o.exposure ?? -3 };
}

`);
rep("rigs: keys.map(k => heroRig(span, k, sc.target || c, sc.rig))", "rigs: sc.rigs ? sc.rigs.map(o => heroRig(span, o.az ?? -135, sc.target || c, o)) : keys.map(k => heroRig(span, k, sc.target || c, sc.rig))");
rep("swing: keys.length > 1", "swing: keys.length > 1 || !!sc.rigs");
// an extrusion ignores its own place and turn in Blender (it turns about its outline's centre): put them into the outline
rep("return { ...base, outline: p.outline.map(([x, y]) => [x * PX, -y * PX]), thick: p.thick * PX, bevel: p.bevel * PX }; });",
  "const er = rad(p.rot || 0), ec = Math.cos(er), es = Math.sin(er); return { ...base, loc: [0, 0, p.z * PX], rot: 0, outline: p.outline.map(([x, y]) => [(x * ec - y * es + p.at[0]) * PX, -(x * es + y * ec + p.at[1]) * PX]), thick: p.thick * PX, bevel: p.bevel * PX }; });");
s += `
/** A machined edge with a crowned land: the polished chamfer, then a top that keeps curving gently (k px over w px), so a softbox slides over it instead of filling it. */
export const crowned = (top, c, k, w, slope = 0.55, flat = 0, edge = 1) => [{ to: c, h: (x, y, d) => top - (c - d) * slope, mat: edge }, { to: Infinity, h: (x, y, d) => { const u = Math.max(0, 1 - (d - c) / w); return top + k * (1 - u * u); }, mat: flat }];
`;
fs.writeFileSync('lib.mjs', s);
s = fs.readFileSync('geo2.mjs', 'utf8');
rep("teethArc, zoned, chamfered, polyField } = L;", "teethArc, zoned, chamfered, crowned, polyField } = L;");
rep("ROSE = [0.86, 0.50, 0.37], ROSE_HI = [0.97, 0.63, 0.49], BRASS = [0.92, 0.66, 0.33];", "ROSE = [0.88, 0.42, 0.235], ROSE_HI = [0.99, 0.56, 0.35], BRASS = [0.92, 0.60, 0.24];");
rep("blued: () => M.polished('blued', [0.035, 0.10, 0.60], 0.17), bluedHi: () => M.polished('blued_edge', [0.09, 0.22, 0.90], 0.14),", "blued: () => M.polished('blued', [0.05, 0.17, 0.86], 0.20), bluedHi: () => M.polished('blued_edge', [0.10, 0.27, 0.95], 0.15),");
rep("geneva: () => M.brushed('geneva', [0.30, 0.295, 0.285], 0.27, { aniso: 0.8, grain: 0.8 })", "geneva: () => M.metal('geneva', [0.24, 0.235, 0.235], 0.24, { finish: 'bead', grain: 0.8 })");
// the rail: a broad convex shoulder outside, a crisp lip, a groove, a ground slope down to the track
cut('export function railProfile(v) {', 'export const rail = ', `export function railProfile(v) {
  const [ro, w] = v.rail, k = w / 22, p = [], add = (q, z, mat, sharp = false) => p.push([ro - q * k, z, mat, sharp]);
  add(22, -8, 2, true); add(22, 0.2, 1, true); add(20.8, 0.9, 3, true); add(15.2, 3.8, 1, true); add(14.3, 4.2, 4, true); add(14.1, 1.6, 4, true); add(12.9, 1.6, 4, true); add(12.7, 6.4, 1, true); add(11.6, 7.1, 0, true);
  // the shoulder: from a nearly flat satin land it rolls over to the wall
  for (let i = 0; i <= 16; i++) { const t = i / 16, q = 11.6 - 11.6 * t; add(q, 7.1 + 1.1 * Math.sin(Math.min(1, t / 0.35) * Math.PI / 2) - 8.4 * Math.pow(Math.max(0, (t - 0.18) / 0.82), 2.4), t < 0.36 ? 0 : 1, i === 6 || i === 16); }
  add(0, -8, 2, true); return p;
}
`);
// screws: a flat black-polished top inside a bright chamfer
cut('export function screw(', '// ---------------- the movement (cockpit)', `export function screw(name, at, z, r, ang, mt, h = 3) {
  const c = Math.max(0.8, r * 0.16), head = [[r, 0, 1, true], [r, h - c * 0.6, 1, true], [r - c, h, 0, true], [r * 0.5, h + 0.16, 0], [0, h + 0.22, 0]];
  return [lathe(\`\${name}_well\`, at, z - 0.2, [[r + 1.3, 0.05, 0, true], [r + 1.2, 0.3, 0, true], [r - 0.2, 0.3, 0, false]], [m.recess()]), lathe(\`\${name}_head\`, at, z, head, [mt, mt]),
    extrude(\`\${name}_slot\`, rrect(0, 0, 2 * r - 0.4, Math.max(1.2, r * 0.22), 0.3, 2), z + h + 0.22, 0.1, 0, m.recess(), at, ang)];
}
`);
// Cotes de Geneve: each stripe is a shallow arch, so its tone runs from light to dark and jumps at the next one
rep("const c30 = Math.cos(rad(-60)), s30 = Math.sin(rad(-60)), wave = (x, y) => { const u = (x * c30 + y * s30) / 15, f = u - Math.floor(u); return 1.0 * Math.sqrt(Math.max(0, 1 - (2 * f - 1) * (2 * f - 1) * 0.96)); };", "const W = 17, c30 = Math.cos(rad(-30)), s30 = Math.sin(rad(-30)), wave = (x, y) => { const u = (x * c30 + y * s30) / W, f = u - Math.floor(u); return 0.17 * W / 4 * (1 - (2 * f - 1) * (2 * f - 1)); };");
rep("z[1].h = (x, y, d) => (wave(x, y) - 0.6) * ease(3.2, 5.5, d);", "z[1].h = (x, y, d) => (wave(x, y) - 0.4) * ease(3.2, 4.6, d);");
rep("zoned(b, 0.4, 5, f, chamfered(11.5, 2.8, 0.55), 2)", "zoned(b, 0.4, 5, f, crowned(11.5, 2.4, 0.75, 5.5), 2)");
rep("zoned([-27, -27, 27, 27], 0.35, 5, cf, chamfered(16, 1.9), 2), [m.steelMirror(), m.steelHi(), m.wall()]", "zoned([-27, -27, 27, 27], 0.35, 5, cf, crowned(16, 1.7, 0.5, 5), 2), [m.steelSpun(), m.steelHi(), m.wall()]");
rep("zoned(b, 0.5, -3, f, chamfered(2.6, 2.2, 0.55), 2)", "zoned(b, 0.5, -3, f, crowned(2.6, 1.8, 0.7, 11), 2)");
// the lens setting: a crisp lip, then a round top (a rolled bezel), a dark rebate on the inside
cut('  // outer half and inner half are cut apart', '/** The sapphire: black', `  // a polished lip either side of a rolled top; inside it steps down into a dark rebate that holds the crystal
  const Z = [{ to: 1.2, h: (x, y, d) => s(x, y) < W / 2 ? 2.5 : 5.2 - (1.2 - d) * 0.6, mat: 1 }, { to: Infinity, h: (x, y, d) => { const u = Math.max(0, 1 - (d - 1.2) / 5.8); return 5.6 + 4.2 * Math.sqrt(Math.max(0, 1 - u * u * 0.86)); }, mat: 0 }];
  return mesh('lens_setting', at, 14, zoned(b, 0.4, -2, g, Z, 2), [m.railHi(), m.railHi(), m.wall(), m.dark()]);
}
`);
// the bridge along the bottom: lobes round its screws, a crowned satin top
cut('export function bar() {', '/** The main hand:', `export function bridgeField(x, y) {
  const [y0, y1, hx] = MECH.bar, r = 6.5, cy = (y0 + y1) / 2 + 1, hh = (y1 - y0) / 2 - 1; const qx = Math.abs(x) - (hx - r), qy = Math.abs(y - cy) - (hh - r); let f = r - Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) - Math.min(Math.max(qx, qy), 0);
  for (const [sx, sy, sr] of MECH.lobes) f = smax(f, sr - Math.hypot(Math.abs(x) - sx, y - sy), 16); return Math.min(f, MECH.bottom - y);
}
export function bar() {
  const [y0, , hx] = MECH.bar, out = [mesh('bar', [0, 0], 14, zoned([-hx - 1, y0 - 24, hx + 1, 240], 0.45, 0, bridgeField, crowned(9, 2.4, 0.7, 6), 2), [m.setting(), m.railHi(), m.wall()])];
  for (const [i, [sx, sy]] of MECH.lobes.entries()) for (const sg of [-1, 1]) out.push(...screw(\`bar_screw\${i}\${sg}\`, [sg * sx, sy], 23.4, 6.2, [20, 75, -30, 50][i * 2 + (sg + 1) / 2], m.blued(), 1.6)); return out;
}
`);
rep("bottom: 239.2 };", "bottom: 239.2, lobes: [[374, 228, 13], [196, 229, 12]] };");
fs.writeFileSync('geo2.mjs', s);
s = fs.readFileSync('all.mjs', 'utf8');
rep("target: [0, -40], rig: opt.rig || {} }", "target: [0, -40], rig: opt.rig || {}, rigs: opt.rigs }");
fs.writeFileSync('all.mjs', s); console.log('ok');
