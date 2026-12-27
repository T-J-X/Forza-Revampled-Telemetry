import fs from 'node:fs';
const ed = (f, list) => { let s = fs.readFileSync(f, 'utf8'); for (const [a, b] of list) { if (s.split(a).length !== 2) throw new Error(f + ': ' + a.slice(0, 60)); s = s.replace(a, () => b); } fs.writeFileSync(f, s); };
ed('geo2.mjs', [
  ["  setting: () =>", `  // thin-ply carbon (ply.mjs): \`at\` is the part's own origin, \`tint\` the dyed quartz plies of the red sector (put on after the render)
  ply: (name, at, light, tint) => M.forged(name, \`\${PLY.dir}/map_\${PLY.view}.png\`, PLY.tile, { direction: \`\${PLY.dir}/dir_\${PLY.view}.png\`, origin_px: [PLY.x0 - at[0], -(PLY.y0 - at[1] + PLY.tile)], coat: 0, dark: 0.006, light, rough: 0.36, aniso: 0.62, sparkle: 1, pv: { at, lo: 0.006, hi: light, tint } }),
  setting: () =>`],
  ["const FC = 'D:/FH6", "export const PLY = { dir: 'C:/Users/Terry/AppData/Local/Temp/claude/s/441424005305/scratchpad/proto/ply', view: 'cockpit', tile: 1440, x0: -720, y0: -320 };\nconst FC = 'D:/FH6"],
  ["export function track(v, at) {", "export function track(v, at, kind = 'enamel') {\n  const K = kind === 'enamel' ? m.enamelK() : m.ply('ply_track', at, 0.16), R = kind === 'enamel' || kind === 'half' ? m.enamelR() : m.ply('ply_red', at, 0.55, [0.62, 0.035, 0.03]);"],
  ["s('track_black', -FAN, -0.05, m.enamelK()), s('track_red', 0.05, LIMIT - 0.1, m.enamelR()), s('track_after', LIMIT + 0.1, FAN, m.enamelK())", "s('track_black', -FAN, -0.05, K), s('track_red', 0.05, LIMIT - 0.1, R), s('track_after', LIMIT + 0.1, FAN, K)"],
  ["[kind === 'carbon' ? m.carbon() : m.geneva(), m.plateEdge(), m.wall()]", "[kind === 'ply' ? m.ply('ply_plate', [0, 0], 0.42) : kind === 'carbon' ? m.carbon() : m.geneva(), m.plateEdge(), m.wall()]"],
]);
ed('prev.mjs', [
  ["if (d.kind === 'ply') { const q = ply(o.v, lx, ly - (d.oy || 0)), lu = lum(o.v, lx, ly - (d.oy || 0)); tx = Math.cos(q.a); ty = Math.sin(q.a); const c = d.lo + (d.hi - d.lo) * lu; col = (d.tint || [1, 1, 1]).map(k => k * c); metal = 1; an = d.aniso; rough = d.rough * (1 - .25 * lu); }", "if (d.pv) { const wx = lx + d.pv.at[0], wy = ly + d.pv.at[1], q = ply(o.v, wx, wy), lu = lum(o.v, wx, wy); tx = Math.cos(q.a); ty = Math.sin(q.a); const c = d.pv.lo + (d.pv.hi - d.pv.lo) * lu; col = (d.pv.tint || [1, 1, 1]).map(k => k * c); metal = 1; an = d.aniso; rough = d.rough * (1 - .45 * lu); }"],
  ["* 0.785)", "* 1.02)"],
  ["const spec = o.lights || L.RIGS[o.rig ?? 'window'], az0 = o.az ?? -135; return spec.map(", "const spec = o.lights || L.RIGS[o.rig ?? 'window'], az0 = o.az ?? -135; return spec.map(q => Array.isArray(q[1]) ? L.panel(q, az0) : q).map("],
]);
ed('lib.mjs', [["export function heroRig(", `/** An overhead panel given by where its reflection lies on a flat face: [name, [x, y] from the target in spans at the rest key, height, w, h, power, colour]; it turns with the key. */
export function panel([name, [x, y], hgt, w, h, power, color], az) { const r = Math.hypot(x, y) || 1e-3; return [name, deg(Math.atan2(y, x)) + 135, deg(Math.atan2(hgt, r)), Math.hypot(r, hgt), w, h, power, color]; }
export function heroRig(`], ["RIGS[o.rig ?? 'window'].map(([name,", "(o.lights || RIGS[o.rig ?? 'window']).map(q => Array.isArray(q[1]) ? panel(q, az) : q).map(([name,"]]);
let s = fs.readFileSync('ply.mjs', 'utf8'); s = s.replace("  writePNG(`${out}/layout_${view}.png`", `  if (process.argv[5]) { // the maps Blender reads: a square tile of ew px, filled where the view is; the direction is averaged over 4 samples, so ply borders shorten to resin
    const T = 4096, k = ew / T, rows = Math.round(eh / k), D = new Float32Array(T * T * 4), C = new Float32Array(T * T * 4), src = readPNG(process.argv[5]); D.fill(0.5); for (let i = 3; i < C.length; i += 4) { C[i] = 1; D[i] = 1; }
    for (let j = 0; j < rows; j++) for (let i = 0; i < T; i++) { const o = (j * T + i) * 4; let cx = 0, cy = 0; for (const [a, b] of [[.25, .25], [.75, .25], [.25, .75], [.75, .75]]) { const p = ply(v, ex + (i + a) * k, ey + (j + b) * k); cx += Math.cos(p.a) / 4; cy += Math.sin(p.a) / 4; } D[o] = .5 + .5 * cx; D[o + 1] = .5 + .5 * cy;
      const sx = (i + .5) / T * src.W - .5, sy = (j + .5) / rows * src.H - .5, x0 = Math.max(0, Math.min(src.W - 2, Math.floor(sx))), y0 = Math.max(0, Math.min(src.H - 2, Math.floor(sy))), fx = sx - x0, fy = sy - y0, g = (a, b) => src.px[(b * src.W + a) * 4]; const c = (g(x0, y0) * (1 - fx) + g(x0 + 1, y0) * fx) * (1 - fy) + (g(x0, y0 + 1) * (1 - fx) + g(x0 + 1, y0 + 1) * fx) * fy; C[o] = C[o + 1] = C[o + 2] = c; }
    writePNG(\`\${out}/map_\${view}.png\`, { W: T, H: T, px: C }, true); writePNG(\`\${out}/dir_\${view}.png\`, { W: T, H: T, px: D }, true); console.log('maps', T, rows); process.exit(0); }
  writePNG(\`\${out}/layout_\${view}.png\``).replace("import { writePNG } from './png.mjs'", "import { writePNG, readPNG } from './png.mjs'"); fs.writeFileSync('ply.mjs', s);
