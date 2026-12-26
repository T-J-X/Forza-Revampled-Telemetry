// Board v4: composites the rendered parts exactly as `clusters/rattrapante_sector/mod.rs` draws them, with the printed dial,
// the lights and the live figures as vectors in the kit's colours. node board4.mjs <pictures dir> <out dir> [--only cockpit|hood] [--states a,b] [--film] [--sweep] [--face dim|dark]
import fs from 'node:fs'; import path from 'node:path'; import { execFileSync } from 'node:child_process'; import { readPNG, writePNG } from './png.mjs';
const REPO = process.env.FH6_REPO || `${process.env.USERPROFILE}/Documents/fh6-worktrees/rattrapante_sector`, VR = `${process.env.USERPROFILE}/Documents/Dash_Tools/bin/visual-review.exe`;
const rad = d => d * Math.PI / 180, deg = r => r * 180 / Math.PI, clamp = (x, a, b) => Math.min(b, Math.max(a, x)), ease = (a, b, x) => { const t = clamp((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); }, f = n => (Math.round(n * 100) / 100).toString();
export const lin = v => v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4, enc = v => v <= 0.0031308 ? Math.max(0, v) * 12.92 : 1.055 * Math.min(1, v) ** (1 / 2.4) - 0.055;
const hx = h => [1, 3, 5].map(i => lin(parseInt(h.slice(i, i + 2), 16) / 255)), css = c => '#' + c.map(v => Math.round(enc(v) * 255).toString(16).padStart(2, '0')).join(''), mix = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t), dim = (c, k) => c.map(v => v * k);
// tokens colorRoles (family classicAnalog; its shift is white, so the dash's shift lamp is the caution amber)
const INK = hx('#F4F7FB'), CAUTION = hx('#FFB020'), WARNING = hx('#FF2D3A'), GO = hx('#2BE37A'), WARM = mix(INK, CAUTION, .12), SHIFT = CAUTION, CREAM = mix(INK, CAUTION, .15), LUMEN = c => .2126 * c[0] + .7152 * c[1] + .0722 * c[2];
export const G = {
  cockpit: { tag: 'cockpit', legend: 16, ax: 1920, ay: 1835, env: [-720, -320, 1440, 560], piv: 640, rail: [878, 22], track: [826, 852], baton: [794, 822, 14], dbl: [12, 4], num: [768.5, 31], lens: [500, 730, 13, 196], fade: [206, 240], bridge: 42, tip: 842, root: 380, speed: [425, 75, 100], unit: [425, 152.5], shot: [-455, 170, .14], name: [331, 171.5, 188, 42], lensFrame: [-182, -752, 364, 280], mech: true },
  hood: { tag: 'hood', legend: 15, ax: 1920, ay: 1760, env: [-880, -220, 1760, 400], piv: 644, rail: [844, 20], track: [796, 820], baton: [766, 792, 12], dbl: [10, 4], num: [740.5, 31], lens: [510, 702, 13, 158], fade: [150, 180], bridge: 0, tip: 812, root: 444, speed: [366, 52, 80], unit: [366, 119], shot: [-369, 112, .14], name: [257, 137.7, 218, 42], lensFrame: [-176, -724, 352, 236], mech: false, fan: 48.75 },
};
/** The movement: the split-seconds wheel's teeth and pins turn with the split hand, two arms and their blade springs clamp it, the column wheel steps. Openings in degrees about each part's own pivot. */
export const M = { teeth: [-262, -484, 524, 84], pitch: 2, pins: [-42, -460, 84, 32], pinAt: 14, leverL: [-292, 122, 176, 84], pivL: [-238, 173], openL: -5, leverR: [116, 122, 216, 118], pivR: [300, 196], openR: 3.2, footL: [-222, 135], bladeL: [-234, 121, 92, 42], flexL: -6.4, footR: [222, 135], bladeR: [142, 121, 92, 42], flexR: 7.6, col: [-300, 190], bridge: [-396, 184, 792, 56], colStep: 360 / 14 };
/** Shadows, px away from the light: 1.28 for each px of height. The split hand stands over the gold one, so it throws a short shadow on it and a longer one on the dial. */
const THROW = { hand: 9, split: 13, near: 4, arm: 11, blade: 6 };
/** The red sector's tick step (rpm): 20 where that leaves 12 px between two ticks, else 50 or 100 (Lead · Design, 2026-12-22, row 129). */
/** Where the scale's idle mark stands, degrees left of 12 o'clock. */
const fanOf = st => st.fan ?? FAN;
/** The lowest rpm the track shows: its ticks run on below idle to its end, never under zero. */
const lowest = st => Math.max(0, st.idle - (FAN - fanOf(st)) * (st.shift - st.idle) / fanOf(st));
export const redStep = (st, r) => [20, 50].find(s => s * rad(LIMIT) * r / (st.max - st.shift) >= 12) || 100;
/** The step of the fine ticks below the shift point (rpm): the first that leaves 7.5 px between two of them. */
export const fineStep = (st, r) => [100, 250].find(s => s * rad(fanOf(st)) * r / (st.shift - st.idle) >= 7.5) || 500;
/** Numbered marks: every 1,000 rpm, or every 2,000 or 5,000 where two numerals of two figures would come closer than 62 px. */
export const markStep = (st, r) => [1, 2, 5].find(n => 1000 * n * rad(fanOf(st)) * r / (st.shift - st.idle) >= 62) || 10;
/** The printed railway: levels against the numerals' print, widths in px (circles, 100, 500 and 1,000 rpm). */
const LINE = JSON.parse(process.env.LINE || '{"arcs":1,"minor":1,"half":1,"w":[0.9,1.1,2.2,3.2],"short":10}');
const FAN = 55, LIMIT = 20, BUILD_FROM = .9, BUILD_LEVEL = .58, ON_LIMITER = .4, /* what the amber lamps keep when the red sector lights: the shift stays the brightest state (RL11) */ FIXED = [-135, -160, -110], TURN = [-60, -90, -120, -150, -180];
/** Picture loader: linear, premultiplied. */
const cache = new Map(); let DIR = '';
export function pic(name) { if (cache.has(name)) return cache.get(name); const p = `${DIR}/${name}.png`; if (!fs.existsSync(p)) { console.log('no', name); cache.set(name, null); return null; } const m = readPNG(p), o = new Float32Array(m.W * m.H * 4); for (let i = 0; i < m.W * m.H; i++) { const a = m.px[i * 4 + 3]; o[i * 4] = lin(m.px[i * 4]) * a; o[i * 4 + 1] = lin(m.px[i * 4 + 1]) * a; o[i * 4 + 2] = lin(m.px[i * 4 + 2]) * a; o[i * 4 + 3] = a; } const r = { W: m.W, H: m.H, px: o }; cache.set(name, r); return r; }
export class Canvas {
  constructor([x, y, w, h]) { this.x = x; this.y = y; this.W = w; this.H = h; this.px = new Float32Array(w * h * 3); }
  /** A sprite over the canvas: `rect` in anchor px, turned `turn` degrees about `pivot`, then shifted; `mask(x, y, lx, ly)` weighs a pixel. */
  sprite(im, rect, w = 1, { pivot = [0, 0], turn = 0, shift = [0, 0], add = false, tint = null, mask = null } = {}) {
    if (!im || w <= 0.002) return; const [rx, ry, rw, rh] = rect, c = Math.cos(rad(turn)), s = Math.sin(rad(turn)), kx = im.W / rw, ky = im.H / rh;
    const cs = [[rx, ry], [rx + rw, ry], [rx, ry + rh], [rx + rw, ry + rh]].map(([x, y]) => { const dx = x - pivot[0], dy = y - pivot[1]; return [pivot[0] + dx * c - dy * s + shift[0], pivot[1] + dx * s + dy * c + shift[1]]; });
    const x0 = Math.max(0, Math.floor(Math.min(...cs.map(q => q[0])) - this.x) - 1), x1 = Math.min(this.W, Math.ceil(Math.max(...cs.map(q => q[0])) - this.x) + 1), y0 = Math.max(0, Math.floor(Math.min(...cs.map(q => q[1])) - this.y) - 1), y1 = Math.min(this.H, Math.ceil(Math.max(...cs.map(q => q[1])) - this.y) + 1);
    for (let j = y0; j < y1; j++) for (let i = x0; i < x1; i++) {
      const X = this.x + i + .5, Y = this.y + j + .5, dx = X - shift[0] - pivot[0], dy = Y - shift[1] - pivot[1], lx = pivot[0] + dx * c + dy * s, ly = pivot[1] - dx * s + dy * c, u = (lx - rx) * kx - .5, v = (ly - ry) * ky - .5; if (u <= -1 || v <= -1 || u >= im.W || v >= im.H) continue;
      const iu = Math.floor(u), iv = Math.floor(v), fu = u - iu, fv = v - iv; let r = 0, g = 0, b = 0, a = 0;
      for (let q = 0; q < 4; q++) { const xx = iu + (q & 1), yy = iv + (q >> 1); if (xx < 0 || yy < 0 || xx >= im.W || yy >= im.H) continue; const k = ((q & 1) ? fu : 1 - fu) * ((q >> 1) ? fv : 1 - fv), n = (yy * im.W + xx) * 4; r += im.px[n] * k; g += im.px[n + 1] * k; b += im.px[n + 2] * k; a += im.px[n + 3] * k; }
      const m = w * (mask ? mask(X, Y, lx, ly) : 1); if (m <= 0) continue; if (tint) { r *= tint[0]; g *= tint[1]; b *= tint[2]; } const n = (j * this.W + i) * 3, keep = add ? 1 : 1 - a * m; this.px[n] = this.px[n] * keep + r * m; this.px[n + 1] = this.px[n + 1] * keep + g * m; this.px[n + 2] = this.px[n + 2] * keep + b * m;
    }
  }
  /** Lays a rendered SVG layer (the canvas's own size) over the canvas. */
  layer(file) { const im = readPNG(file); for (let i = 0; i < this.W * this.H; i++) { const a = im.px[i * 4 + 3]; if (a <= 0) continue; for (let c = 0; c < 3; c++) this.px[i * 3 + c] = this.px[i * 3 + c] * (1 - a) + lin(im.px[i * 4 + c]) * a; } }
  image() { const o = new Float32Array(this.W * this.H * 4); for (let i = 0; i < this.W * this.H; i++) { for (let c = 0; c < 3; c++) o[i * 4 + c] = enc(this.px[i * 3 + c]); o[i * 4 + 3] = 1; } return { W: this.W, H: this.H, px: o }; }
}
/** One constant level for the still print: numerals, unit, the car's logo. */
export const printK = face => .62 * face / LUMEN(WARM);
/** Face light, as the shared `common/face_light.rs`: Dark puts the print at 0.195 and the still metal's 95th percentile at 0.195 and its highlights at 0.35, by one factor for all of it; Dim lies halfway in stops. Hands, figures and lights keep theirs. */
export function faceOf(choice, dir) {
  if (choice === 'real') return { print: 1, metal: 1 }; const names = ['plate_cockpit', 'plate_hood', 'baton_cockpit', 'baton_hood', 'double_cockpit', 'double_hood', 'setting_cockpit', 'setting_hood', 'wheel_teeth', 'wheel_pins', 'lever_l', 'lever_r', 'blade_l', 'blade_r', 'column_wheel', 'column_screw', 'bridge'], worst = [0, 0];
  for (const n of names) for (let k = 0; k < 5; k++) { const p = `${dir}/${n}_k${k}.png`; if (!fs.existsSync(p)) continue; const m = readPNG(p), a = []; for (let i = 0; i < m.W * m.H; i++) if (m.px[i * 4 + 3] > .5) a.push(.2126 * lin(m.px[i * 4]) + .7152 * lin(m.px[i * 4 + 1]) + .0722 * lin(m.px[i * 4 + 2])); a.sort((p, q) => p - q); const q = [a[Math.floor(.95 * a.length)], a[a.length - 1]]; if (q[0] > worst[0]) worst[0] = q[0]; if (q[1] > worst[1]) worst[1] = q[1]; }
  const dark = { print: .195 / .62, metal: Math.min(.195 / worst[0], .35 / worst[1], 1) }; console.log('still metal: worst p95', worst[0].toFixed(3), 'highest', worst[1].toFixed(3), 'dark factor', dark.metal.toFixed(3)); return choice === 'dark' ? dark : { print: Math.sqrt(dark.print), metal: Math.sqrt(dark.metal) };
}
/** How much of a pixel a sprite covers, turned about `pivot`: what another part's short shadow is clipped to. */
const cover = (im, [rx, ry, rw, rh], pivot, turn) => { if (!im) return () => 0; const c = Math.cos(rad(turn)), s = Math.sin(rad(turn)); return (X, Y) => { const dx = X - pivot[0], dy = Y - pivot[1], u = Math.round((pivot[0] + dx * c + dy * s - rx) * im.W / rw - .5), v = Math.round((pivot[1] - dx * s + dy * c - ry) * im.H / rh - .5); return u < 0 || v < 0 || u >= im.W || v >= im.H ? 0 : im.px[(v * im.W + u) * 4 + 3]; }; };
/** True while the shift lamps are lit: sunk on the limiter, and dark for good where there is no gear to shift to (RL17). */
export const amberOf = (st, stage) => stage === 'shift' || (stage === 'limiter' && !st.noCue);
export const stageOf = st => st.limiter || st.rpm >= .985 * st.max ? 'limiter' : st.noCue ? 'rest' : st.rpm >= st.shift ? 'shift' : st.rpm >= BUILD_FROM * st.shift ? 'build' : 'rest';
export const angle = (st, rpm) => rpm <= st.shift ? Math.max(-FAN, fanOf(st) * ((rpm - st.idle) / (st.shift - st.idle) - 1)) : Math.min(LIMIT, LIMIT * (rpm - st.shift) / (st.max - st.shift));
const bandCol = d => Math.abs(d) <= 100 ? GO : Math.abs(d) <= 300 ? CAUTION : WARNING;
/** Advance of a Jost 800 figure 0 to 9, em (jost.mjs measures them). */
const JOST = [.681, .527, .682, .643, .732, .669, .697, .626, .651, .697];
/** Cap height of a numeral: two figures are set smaller, so that they clear the lens as well as the batons. */
export const numCap = (v, s) => s.length > 1 ? v.num[1] * .86 : v.num[1];
/** Radius of a numeral's centre: the outermost corner of its box stays 10 px inside the batons at every angle. */
export const numR = (v, s, q) => { const h = numCap(v, s), w = [...s].reduce((t, c) => t + JOST[+c], 0) * h / .70; return v.baton[0] - 10.2 - (h / 2 * Math.cos(rad(q)) + w / 2 * Math.abs(Math.sin(rad(q)))); };
/** Where numeral `s` of the mark at `q` stands: at its mark, or to the right of the hand at rest on the limiter, 10 px clear of it, where the hand would cover it. */
const HAND = 11, numAt = (v, s, q) => { const h = numCap(v, s), w = [...s].reduce((t, c) => t + JOST[+c], 0) * h / .70, off = deg((HAND + 12 + Math.hypot(w / 2 * Math.cos(rad(LIMIT)), h / 2 * Math.sin(rad(LIMIT)))) / numR(v, s, LIMIT)); return LIMIT - q < off ? LIMIT + off : q; };
/** Under the gear the hands lie in the shade of its setting, so they stay behind the figure (the glass is clear); and the figure's dark edge, px (both sides). */
const SHADE = +(process.env.SHADE || .5), KEYLINE = +(process.env.KEYLINE || 4);
/** The vector layers of one state: lights, print, numerals, gear, figures. */
export function vectors(v, st, opt = {}) {
  st = { ...st, fan: v.fan };
  const [ex, ey, ew, eh] = v.env, X = x => x - ex, Y = y => y - ey, P = (r, a) => [X(r * Math.sin(rad(a))), Y(v.piv - r * Math.cos(rad(a)))], stage = stageOf(st), am = angle(st, st.rpm), as = st.split != null ? angle(st, st.split) : am, ab = angle(st, BUILD_FROM * st.shift), [ri, ro] = v.track, face = opt.face ?? { print: 1, metal: 1 }, numK = printK(face.print), ghost = 1.6 * face.print;
  const arc = (r, a0, a1) => { const [x0, y0] = P(r, a0), [x1, y1] = P(r, a1); return `M${f(x0)} ${f(y0)} A${f(r)} ${f(r)} 0 0 1 ${f(x1)} ${f(y1)}`; }, line = (p, q, c, w, x = '') => `<line x1="${f(p[0])}" y1="${f(p[1])}" x2="${f(q[0])}" y2="${f(q[1])}" stroke="${css(c)}" stroke-width="${w}" ${x}/>`;
  const wrap = b => `<svg xmlns="http://www.w3.org/2000/svg" width="${ew}" height="${eh}" viewBox="0 0 ${ew} ${eh}">${b}</svg>`, T = (s, x, y, font, w, cap, capK, c, o = '') => `<text x="${f(x)}" y="${f(y + cap / 2)}" font-family="${font}" font-weight="${w}" font-size="${f(cap / capK)}" fill="${css(c)}" text-anchor="middle" ${o}>${s}</text>`;
  const fills = []; let a = '<defs><filter id="g" x="-30%" y="-60%" width="160%" height="220%"><feGaussianBlur stdDeviation="6"/></filter></defs>'; const rm = .5 * (ri + ro), w = ro - ri - 1.2;
  const fill = (a0, a1, paint, glow) => { if (a1 - a0 < .05) return; fills.push([a0, a1]); a += (glow ? `<path d="${arc(rm, a0, a1)}" stroke="${glow[0]}" stroke-width="${w}" fill="none" opacity="${glow[1]}" filter="url(#g)"/>` : '') + `<path d="${arc(rm, a0, a1)}" stroke="${paint}" stroke-width="${w}" fill="none"/>`; };
  if (stage === 'build' && !st.coach) { const [x0, y0] = P(ro, ab), [x1, y1] = P(ro, am), tip = mix(CREAM, SHIFT, .55); a += `<defs><linearGradient id="bf" gradientUnits="userSpaceOnUse" x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}"><stop offset="0" stop-color="${css(dim(CREAM, BUILD_LEVEL))}"/><stop offset="1" stop-color="${css(dim(tip, BUILD_LEVEL))}"/></linearGradient></defs>`; fill(ab, am, 'url(#bf)', [css(tip), .10]); }
  const amberK = stage === 'limiter' ? ON_LIMITER : 1; if (amberOf(st, stage)) fill(ab, 0, css(dim(SHIFT, amberK)), [css(dim(SHIFT, amberK)), .22]);
  if (stage === 'limiter') fill(0, LIMIT, css(WARNING), [css(WARNING), .22]);
  if (st.coach && st.split != null) { const c = dim(bandCol(st.split - st.shift), .95); fill(Math.min(as, 0), Math.max(as, 0), css(c), [css(c), .22]); }
  // the printed railway
  let b = ''; const RP = +(process.env.RAIL || 1), pr = k => dim(WARM, numK * k * RP), lines = pr(LINE.arcs), tick = pr(LINE.minor), mid = pr(LINE.half), major = pr(1), shadowed = dim(WARM, .06), under = q => fills.some(([p, r]) => q > p - .02 && q < r + .02);
  // white print on the dark ply (ref_06, ref_09); over a lit stretch the same print stands dark against the light behind it
  { const cuts = [angle(st, lowest(st)), ...fills.flat().sort((p, q) => p - q), LIMIT]; for (const r of [ri + 3, ro - 3]) for (let i = 0; i + 1 < cuts.length; i++) if (cuts[i + 1] - cuts[i] > .02) b += `<path d="${arc(r, cuts[i], cuts[i + 1])}" stroke="${css(under(.5 * (cuts[i] + cuts[i + 1])) ? shadowed : lines)}" stroke-width="${LINE.w[0]}" fill="none"/>`; }
  for (const [lo, hi, fine] of [[lowest(st), st.shift, fineStep(st, ri + 3)], [st.shift + 1, st.max, 100]]) for (const [step, c, sw, out] of [[fine, tick, LINE.w[1], ro - LINE.short], [500, mid, LINE.w[2], ro - 3], [1000, major, LINE.w[3], ro - 3]]) for (let r = Math.ceil(lo / step) * step; r <= hi; r += step) { const q = angle(st, r); b += line(P(ri + 3, q), P(out, q), under(q) ? shadowed : c, sw); }
  { const s = redStep(st, ri + 3); if (s < 100) for (let r = Math.ceil((st.shift + 1) / s) * s; r < st.max; r += s) if (r % 100) { const q = angle(st, r); b += line(P(ri + 3, q), P(ri + 11, q), under(q) ? shadowed : tick, LINE.w[1]); } }
  if (st.coach) for (const [d, c] of [[-300, CAUTION], [-100, GO], [100, GO]]) { /* the coach's bands are lamps: dark outside the coach */ const q = angle(st, st.shift + d); b += line(P(ri, q), P(ro + 4, q), dim(c, .7), 2.2); }
  // the scale's unit in the flange's free stretch, set round it as ref_06 sets its maker's name
  { const cap = v.legend, r = rm - cap / 2; b += `<path id="unit" d="${arc(r, LIMIT, FAN)}" fill="none"/><text font-family="Jost" font-weight="800" font-size="${f(cap / .70)}" letter-spacing="${f(.16 * cap / .70)}" fill="${css(pr(1))}" text-anchor="middle"><textPath href="#unit" startOffset="50%">RPM × 1000</textPath></text>`; }
  const marks = [], every = markStep(st, v.num[0]); for (let k = Math.max(1, Math.ceil(lowest(st) / 1000)); k <= Math.floor(st.max / 1000); k++) { if (k % every) continue; const q = angle(st, k * 1000); /* a mark whose numeral would hang over the envelope's edge is left out, baton and all */ if (Math.abs(q) >= 2.4 && q < LIMIT + .01 && v.piv - numR(v, String(k), q) * Math.cos(rad(q)) + numCap(v, String(k)) / 2 <= ey + eh - 4) marks.push([k, q, numAt(v, String(k), q)]); }
  const n = marks.map(([k, , q]) => { const [x, y] = P(numR(v, String(k), q), q); return T(String(k), x, y, 'Jost', 800, numCap(v, String(k)), .70, dim(WARM, numK)); }).join('');
  const [r0, r1, , cap0] = v.lens, [gx, gy] = P(.5 * (r0 + r1), 0), cap = String(st.gear).length > 1 ? cap0 * .78 : cap0, g = T(st.gear, gx, gy, 'Saira Condensed', 800, cap, .688, WARM, 'stroke="#000" stroke-width="' + KEYLINE + '" paint-order="stroke" stroke-linejoin="round"'), h = v.lens[2], [ax, ay] = P(r1, -h), [bx, by] = P(r1, h), [dx, dy] = P(r0, h), [fx, fy] = P(r0, -h), shade = `<path d="M${f(ax)} ${f(ay)} A${r1} ${r1} 0 0 1 ${f(bx)} ${f(by)} L${f(dx)} ${f(dy)} A${r0} ${r0} 0 0 0 ${f(fx)} ${f(fy)} Z" fill="#000" fill-opacity="${SHADE}"/>`;
  let e = ''; { const [sx, sy, sc] = v.speed, s = String(Math.round(st.speed)), em = sc / .688, cell = (.489 + .035) * em; [...s].forEach((ch, i) => { e += T(ch, X(sx) + (i - (s.length - 1) / 2) * cell, Y(sy), 'Saira Condensed', 600, sc, .688, WARM); }); e += T(st.unit || 'mph', X(v.unit[0]), Y(v.unit[1]), 'Jost', 800, 25, .70, dim(WARM, numK), 'letter-spacing="0.8"'); }
  if (st.brand) { const [nx, ny, nw, nh] = v.name, em = 18 / .75, at = [X(nx + nw / 2) + .15 * em, Y(ny + nh / 2)]; for (const [d, c] of [[1, [0, 0, 0]], [0, dim(WARM, numK)]]) e += T(st.brand, at[0] + d, at[1] + d, 'Michroma', 400, 18, .75, c, 'letter-spacing="' + f(.30 * em) + '"'); }
  { const [sx, sy, k] = v.shot, cx = X(sx), cy = Y(sy), ring = dim(WARM, .08 * ghost), ring1 = dim(WARM, .11 * ghost); e += `<circle cx="${cx}" cy="${cy}" r="${100 * k}" fill="none" stroke="${css(ring1)}" stroke-width="1.4"/>` + [[-12, 12], [41, 319]].map(([a0, a1]) => { const R = 300 * k, q = a => [cx + R * Math.sin(rad(a)), cy - R * Math.cos(rad(a))], [x0, y0] = q(a0), [x1, y1] = q(a1); return `<path d="M${f(x0)} ${f(y0)} A${R} ${R} 0 ${a1 - a0 > 180 ? 1 : 0} 1 ${f(x1)} ${f(y1)}" fill="none" stroke="${css(ring)}" stroke-width="1.4"/>`; }).join('') + (([dx, dy, h, w]) => line([cx - dx - h, cy + dy], [cx - dx + h, cy + dy], pr(1), w) + line([cx + dx - h, cy + dy], [cx + dx + h, cy + dy], pr(1), w) + line([cx + dx, cy + dy - h], [cx + dx, cy + dy + h], pr(1), w))([20, -40, 7, 4]) + line([cx - 50, cy], [cx + 50, cy], ring, 1.2) + line([cx, cy - 50], [cx, cy + 50], ring, 1.2);
    st.shots.forEach((d, i) => { const x = cx + clamp(d * k, -42, 42), y = cy + (i - 2) * 9, last = i === st.shots.length - 1, c = dim(bandCol(d), .5 + .12 * i); e += `<circle cx="${f(x)}" cy="${f(y)}" r="${(last ? 7.5 : 5.5) + 1.8}" fill="#000"/><circle cx="${f(x)}" cy="${f(y)}" r="${last ? 7.5 : 5.5}" fill="${css(c)}" ${last ? `stroke="${css(WARM)}" stroke-width="1.2"` : ''}/>`; }); }
  return { stage, am, as, ab, fills, marks, face, svg: { a: wrap(a), b: wrap(b), n: wrap(n), g: wrap(shade + g), e: wrap(e) } };
}
/** Draws one state: the sprites and the rendered layers, in the dash's order. */
export function compose(v, st, V, file) {
  st = { ...st, fan: v.fan };
  const c = new Canvas(v.env), piv = [0, v.piv], t = v.tag, light = -135 + 25 * clamp((st.g || 0) / 1.5, -1, 1), lean = clamp((light + 135) / 25, -1, 1), at = r => [r[0], r[1] + v.piv, r[2], r[3]], away = [-Math.cos(rad(light)), -Math.sin(rad(light))];
  const still = V.face.metal === 1 ? null : [V.face.metal, V.face.metal, V.face.metal], fixed = (n, rect, o = {}) => { const q = { tint: still, ...o }; c.sprite(pic(`${n}_k0`), rect, 1, q); if (lean) c.sprite(pic(`${n}_k${lean < 0 ? 1 : 2}`), rect, Math.abs(lean), q); }, near = a => { const q = clamp((a - TURN[0]) / (TURN[1] - TURN[0]), 0, 4), i = Math.min(Math.floor(q), 3); return [i, i + 1, q - i]; };
  const turning = (n, rect, pivot, turn, o = {}) => { const [i, j, k] = near(light - turn); c.sprite(pic(`${n}_k${i}`), rect, 1, { pivot, turn, ...o }); c.sprite(pic(`${n}_k${j}`), rect, k, { pivot, turn, ...o }); }, thrown = (n, rect, pivot, turn, px, o = {}) => c.sprite(pic(`${n}_shadow`), rect, 1, { pivot, turn, shift: [away[0] * px, away[1] * px], ...o });
  const wrapA = (a, p) => a - Math.round(a / p) * p, held = st.split != null && st.jaw !== 'open', open = st.open ?? (held ? 0 : 1), { am, as, ab, stage } = V;
  fixed(`plate_${t}`, v.env); { const [b0, b1] = v.baton, dh = Math.ceil(v.dbl[0] + v.dbl[1] / 2 + 4); fixed(`double_${t}`, [-dh, v.piv - b1 - 6, 2 * dh, b1 - b0 + 10]); } // under the lamps' light, which falls on it
  if (v.mech) {
    // the ring lies in the plate's picture and looks the same at any angle; its teeth and pins go with the split hand
    fixed('wheel_teeth', at(M.teeth), { pivot: piv, turn: wrapA(as, M.pitch) });
    { const a = as + M.pinAt; if (Math.abs(a) < 36) turning('wheel_pins', at(M.pins), piv, a, { tint: still }); }
    for (const [n, r, q, d] of [['lever_l', M.leverL, M.pivL, M.openL], ['lever_r', M.leverR, M.pivR, M.openR]]) { thrown(n, r, q, d * open, THROW.arm); fixed(n, r, { pivot: q, turn: d * open }); }
    for (const [n, r, q, d] of [['blade_l', M.bladeL, M.footL, M.flexL], ['blade_r', M.bladeR, M.footR, M.flexR]]) { thrown(n, r, q, d * open, THROW.blade); fixed(n, r, { pivot: q, turn: d * open }); }
    const sq = h => [M.col[0] - h, M.col[1] - h, 2 * h, 2 * h]; turning('column_wheel', sq(38), M.col, wrapA((st.colStep || 0) * M.colStep, 360 / 7), { tint: still }); fixed('column_screw', sq(14));
  }
  c.layer(file('a')); const [ri, ro] = v.track, polarOf = (x, y) => [Math.hypot(x, y - v.piv), deg(Math.atan2(x, v.piv - y))], fr = [-260, v.piv - v.rail[0] - 10, 690, v.rail[0] + 10 + v.lensFrame[1] + v.lensFrame[3]];
  const shade = pic(`track_shade_${t}`); if (shade && V.fills.length) c.sprite(shade, [-260, Math.floor(v.piv - ro - 4), shade.W, shade.H], 1, { mask: (x, y) => { const [, a] = polarOf(x, y); return V.fills.some(([p, q]) => a >= p && a <= q) ? 1 : 0; } });
  const off = (x, y) => { const [r] = polarOf(x, y); return r > ri + .5 && r < ro - .5 ? 0 : 1; }, lit = amberOf(st, stage), shiftLamp = dim(SHIFT, stage === 'limiter' ? ON_LIMITER : 1);
  const amber = lit ? shiftLamp : stage === 'build' && !st.coach ? dim(mix(CREAM, SHIFT, .4), BUILD_LEVEL * clamp((am - ab) / -ab, 0, 1)) : null; if (amber) c.sprite(pic(`spill_shift_${t}`), fr, 1, { add: true, tint: amber, mask: off });
  if (stage === 'limiter') c.sprite(pic(`spill_red_${t}`), fr, 1, { add: true, tint: WARNING, mask: off });
  const strobe = stage === 'limiter' ? (st.strobeOn === false ? .2 : 1) : 0, inlay = stage === 'limiter' ? dim(INK, strobe) : null, /* dark until the limiter (Lead · Design 2026-12-22) */ [b0, b1, bw] = v.baton; if (inlay) c.sprite(pic(`spill_inlay_${t}`), [-20, v.piv - b1 - 18, 40, 40], 1, { add: true, tint: inlay });
  c.layer(file('b')); for (const [, a] of V.marks) turning(`baton_${t}`, [-bw / 2 - 4, v.piv - b1 - 4, bw + 8, b1 - b0 + 8], piv, a, { tint: still }); c.layer(file('n'));
  const root = a => { if (Math.abs(a) <= v.bridge) return null; const k = Math.max(.1, Math.cos(rad(a))), g = (v.piv - v.fade[1]) / k, s = (v.piv - v.fade[0]) / k; return (x, y, lx, ly) => clamp((v.piv - ly - g) / (s - g), 0, 1) ** 2.2; }, hr = h => [-h, v.piv - v.tip - 6, 2 * h, v.tip + 6 - v.root + 4];
  const gold = cover(pic(`hand_${t}_k0`), hr(16), piv, am), fall = root(as) || (() => 1);
  thrown(`hand_${t}`, hr(16), piv, am, THROW.hand, { mask: root(am) }); thrown(`split_${t}`, hr(6), piv, as, THROW.split, { mask: root(as) }); turning(`hand_${t}`, hr(16), piv, am, { mask: root(am) }); if (lit) c.sprite(pic(`spill_lume_${t}`), hr(16), 1, { add: true, pivot: piv, turn: am, tint: shiftLamp, mask: root(am) });
  c.sprite(pic(`split_${t}_near`), hr(6), 1, { pivot: piv, turn: as, shift: [away[0] * THROW.near, away[1] * THROW.near], mask: (x, y, lx, ly) => gold(x, y) * fall(x, y, lx, ly) }); turning(`split_${t}`, hr(6), piv, as, { mask: root(as) });
  if (v.mech) fixed('bridge', M.bridge); c.layer(file('g'));
  const lf = at(v.lensFrame); c.sprite(pic(`crystal_${t}_k0`), lf, 1 - Math.abs(lean), { add: true, tint: still }); if (lean) c.sprite(pic(`crystal_${t}_k${lean < 0 ? 1 : 2}`), lf, Math.abs(lean), { add: true, tint: still }); fixed(`setting_${t}`, lf); if (lit) c.sprite(pic(`spill_lens_${t}`), fr, 1, { add: true, tint: shiftLamp });
  c.layer(file('e')); if (st.brand) return c; const logo = LOGO(), [nx, ny, nw, nh] = v.name, pad = nh * .12, k = Math.min((nw - 2 * pad) / logo.W, (nh - 2 * pad) / logo.H), lr = [nx + nw / 2 - logo.W * k / 2, ny + nh / 2 - logo.H * k / 2 - .02 * nh, logo.W * k, logo.H * k]; c.sprite(logo, lr, .8, { tint: [0, 0, 0], shift: [1, 1] }); c.sprite(logo, lr, 1, { tint: dim(WARM, printK(V.face.print)) });
  return c;
}
let logoIm = null; const LOGO = () => { if (logoIm) return logoIm; const m = readPNG(`${REPO}/assets/logos/porsche_dial.png`), k = Math.max(1, Math.floor(m.W / 213)), W = Math.floor(m.W / k), H = Math.floor(m.H / k), o = new Float32Array(W * H * 4); for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) { let a = 0; for (let j = 0; j < k; j++) for (let i = 0; i < k; i++) a += m.px[((y * k + j) * m.W + x * k + i) * 4 + 3]; a /= k * k; o.set([a, a, a, a], (y * W + x) * 4); } return (logoIm = { W, H, px: o }); };
export const base = { idle: 900, shift: 7760, max: 8000, shots: [-140, 60, 230, -40, 20], colStep: 0, split: null, coach: false, limiter: false, g: 0 };
export const STATES = [
  { ...base, id: '01_idle', rpm: 900, speed: 0, gear: 'N' }, { ...base, id: '02_mid_cruise', rpm: 4600, speed: 80, gear: '4' }, { ...base, id: '03_build_up', rpm: 7350, speed: 106, gear: '4' }, { ...base, id: '04_shift', rpm: 7800, speed: 113, gear: '4' },
  { ...base, id: '05_limiter', rpm: 8000, speed: 116, gear: '4', limiter: true, strobeOn: true }, { ...base, id: '05b_limiter_off', rpm: 8000, speed: 116, gear: '4', limiter: true, strobeOn: false }, { ...base, id: '06_drift_braking', rpm: 5600, speed: 60, gear: '3', split: 7500, coach: true, colStep: 1, g: 1.5, shots: [60, 230, -40, 20, -260] },
];
const fs0 = { ...base, speed: 73, gear: '3', rpm: 7500 }, after = [60, 230, -40, 20, -260];
export const FILM = [
  { ...fs0, id: 'f0' }, { ...fs0, id: 'f1', split: 7500, coach: true, colStep: 1, gear: '4' }, { ...fs0, id: 'f2', rpm: 6400, split: 7500, coach: true, colStep: 1, gear: '4' }, { ...fs0, id: 'f3', rpm: 5580, split: 7500, coach: true, colStep: 1, gear: '4' },
  { ...fs0, id: 'late', speed: 79, rpm: 5900, split: 7860, coach: true, colStep: 1, gear: '4', shots: [230, -40, 20, -260, 100] },
  { ...fs0, id: 'f4', rpm: 5580, split: 5772, open: .55, colStep: 2, gear: '4' }, { ...fs0, id: 'f5', rpm: 5580, split: null, colStep: 2, gear: '4', shots: after } ];
/** The zone under the speed with a driver's name in place of the car's logo, and the widest gear. */
export const NAME = [{ ...base, id: 'name_TJX', rpm: 4600, speed: 80, gear: '4', brand: 'TJX' }, { ...base, id: 'gear_10', rpm: 4600, speed: 131, gear: '10' }];
export const SWEEP = [['x1', '6', 129, 6200], ['x2', '7', 158, 6900], ['x3', '2', 45, 3300], ['x4', '1', 22, 2100], ['x5', '5', 93, 5100], ['x6', 'R', 6, 1500]].map(([id, gear, speed, rpm]) => ({ ...base, id, gear, speed, rpm }));
/** Other engines (RL22): a low-rev car, a high-rev car, and an EV, which has no shift cue. */
const low = { ...base, idle: 700, shift: 4200, max: 4500 }, high = { ...base, idle: 2000, shift: 11600, max: 12500 }, ev = { ...base, idle: 0, shift: 15900, max: 16000, noCue: true, shots: [] };
export const CARS = [{ ...low, id: 'low_cruise', rpm: 2300, speed: 52, gear: '5' }, { ...low, id: 'low_shift', rpm: 4260, speed: 61, gear: '3' }, { ...low, id: 'low_limiter', rpm: 4500, speed: 65, gear: '3', limiter: true }, { ...high, id: 'high_cruise', rpm: 7200, speed: 96, gear: '4' }, { ...high, id: 'high_shift', rpm: 11720, speed: 141, gear: '4' }, { ...high, id: 'high_limiter', rpm: 12500, speed: 150, gear: '4', limiter: true }, { ...ev, id: 'ev_cruise', rpm: 6400, speed: 71, gear: '1' }, { ...ev, id: 'ev_limiter', rpm: 16000, speed: 178, gear: '1', limiter: true }];
export function full(v, c) { const W = 3840, H = 2160, o = new Float32Array(W * H * 4); for (let i = 0; i < W * H; i++) o[i * 4 + 3] = 1; const im = c.image(), X = v.ax + v.env[0], Y = v.ay + v.env[1]; for (let y = 0; y < im.H; y++) o.set(im.px.subarray(y * im.W * 4, (y + 1) * im.W * 4), ((Y + y) * W + X) * 4); return { W, H, px: o }; }
export function run(dir, out, jobs, opt = {}) {
  DIR = dir; const tail = opt.tail || ''; fs.mkdirSync(`${out}/svg`, { recursive: true }); fs.mkdirSync(`${out}/ov`, { recursive: true }); const V = jobs.map(j => vectors(j.v, j.st, opt));
  for (const tag of ['cockpit', 'hood']) { const list = []; jobs.forEach((j, i) => { if (j.v.tag !== tag) return; for (const k in V[i].svg) { const p = `${out}/svg/${tag}_${j.st.id}_${k}.svg`; fs.writeFileSync(p, V[i].svg[k]); list.push(p); } }); const e = G[tag].env; for (let k = 0; k < list.length; k += 40) execFileSync(VR, ['render-svg', ...list.slice(k, k + 40), '--size', `${e[2]}x${e[3]}`, '--background', 'none', '--out', `${out}/ov`], { stdio: ['ignore', 'ignore', 'inherit'] }); }
  return jobs.map((j, i) => { const c = compose(j.v, j.st, V[i], k => `${out}/ov/${j.v.tag}_${j.st.id}_${k}.png`), n = `${j.v.tag}_${j.st.id}${tail}`; writePNG(`${out}/crop_${n}.png`, c.image()); if (opt.full !== false) writePNG(`${out}/full_${n}.png`, full(j.v, c)); console.log('built', n); return c; });
}
if (/[\\/]board4\.mjs$/.test(process.argv[1] || '')) {
  const a = process.argv.slice(2), val = k => a.includes(k) ? a[a.indexOf(k) + 1] : null, face = val('--face') || 'real', only = val('--only'), pick = val('--states')?.split(','), jobs = [];
  for (const v of [G.cockpit, G.hood]) { if (only && only !== v.tag) continue; for (const st of a.includes('--film') ? FILM : a.includes('--sweep') ? SWEEP : a.includes('--cars') ? CARS : a.includes('--name') ? NAME : STATES) if (!pick || pick.some(p => st.id.startsWith(p))) jobs.push({ v, st }); }
  run(a[0], a[1], jobs, { face: faceOf(face, a[0]), tail: face === 'real' ? '' : `_${face.toUpperCase()}`, full: !a.includes('--crop') });
}
