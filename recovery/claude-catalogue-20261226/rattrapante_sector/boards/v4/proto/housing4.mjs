// The plate's carbon stands at the level of the real plate in the game (orch-scrim, review/raised/four_cars.png: p95 0.06 to 0.07 linear).
// The chamfer after Lead · Design's ruling G29: base 0.10 to 0.18 on the lit side, a catch of at most 0.35 on the arc that faces the key, p95 at most 0.20.
// The dash in its opening: the black field follows the fan 12 px outside the rail and its cut ends and closes under the bridge; its edge is one 3 px chamfer.
// node housing4.mjs <board dir> <state> <plate texture> <out.png> [x0,y0,w,h]
import { readPNG, writePNG } from './png.mjs'; import { G } from './board4.mjs';
const [, , B, ST, TEX, OUT, FR = '-800,-300,1600,620'] = process.argv, v = G.cockpit, [X0, Y0, W, H] = FR.split(',').map(Number), rad = d => d * Math.PI / 180, clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const lin = c => c <= .04045 ? c / 12.92 : ((c + .055) / 1.055) ** 2.4, enc = c => c <= .0031308 ? c * 12.92 : 1.055 * Math.min(1, c) ** (1 / 2.4) - .055;
const AIR = 12, R = v.rail[0] + AIR, BOTTOM = 252, FAN = 55, s = Math.sin(rad(FAN)), c = Math.cos(rad(FAN)), smin = (a, b, k) => { const q = Math.max(k - Math.abs(a - b), 0) / k; return Math.min(a, b) - q * q * k * .25; };
/** Two edges at a right angle, their corner rounded to `r` px. */
const corner = (a, b, r) => a < r && b < r ? r - Math.hypot(r - a, r - b) : Math.min(a, b);
/** Distance to the opening's edge, positive inside, its corners rounded. */
export const field = (x, y) => { const px = Math.abs(x), py = v.piv - y, disc = R - Math.hypot(px, py), side = (s * py - c * px) + AIR + 6.5, floor = BOTTOM - y; return smin(corner(disc, side, 12), floor, 60); };
const PLATE = 0.207, edge = [];
const im = readPNG(`${B}/crop_cockpit_${ST}.png`), tx = readPNG(TEX), o = new Float32Array(W * H * 4), CH = 3, L = [-Math.SQRT1_2, -Math.SQRT1_2];
/** One 4K px of the plate, which is rendered at two texels a px. */
const texel = (x, y) => { const a = [0, 0, 0]; for (let q = 0; q < 4; q++) { const u = (2 * Math.floor(x) + (q & 1)) % tx.W, w = (2 * Math.floor(y) + (q >> 1)) % tx.H, k = (w * tx.W + u) * 4; for (let i = 0; i < 3; i++) a[i] += PLATE * lin(tx.px[k + i]) / 4; } return a; };
for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) { const acc = [0, 0, 0]; for (let q = 0; q < 9; q++) { const x = X0 + i + (q % 3 + .5) / 3, y = Y0 + j + (Math.floor(q / 3) + .5) / 3, d = field(x, y); let col;
    if (d < -CH) { col = texel(x - X0, y - Y0); const sh = 1 - .55 * clamp(1 + (d + CH) / 7, 0, 1) * clamp(.5 + .5 * ((x * L[0] + (y - 60) * L[1]) < 0 ? 1 : -1), .35, 1); col = col.map(t => t * sh); }
    else if (d < 0) { const e = .5, nx = -(field(x + e, y) - field(x - e, y)), ny = -(field(x, y + e) - field(x, y - e)), l = Math.hypot(nx, ny) || 1, f = clamp((nx * L[0] + ny * L[1]) / l, -1, 1), s0 = clamp((f + .35) / 1.2, 0, 1), th = Math.acos(f) * 180 / Math.PI, t = .02 + .14 * s0 * s0 * (3 - 2 * s0) + .17 * Math.exp(-((th / 4) ** 2)); col = [t, t * .985, t * .96]; if (q === 4) edge.push(t); }
    else { const u = Math.floor(x - v.env[0]), w = Math.floor(y - v.env[1]); col = [0, 0, 0]; if (u >= 0 && w >= 0 && u < im.W && w < im.H) { const k = (w * im.W + u) * 4; col = [0, 1, 2].map(n => lin(im.px[k + n])); } }
    for (let n = 0; n < 3; n++) acc[n] += col[n] / 9; }
  const k = (j * W + i) * 4; for (let n = 0; n < 3; n++) o[k + n] = enc(acc[n]); o[k + 3] = 1; }
// every lit pixel of the dash must lie at least 12 px inside the edge
let near = 1e9, at = null, out = 0; for (let y = 0; y < im.H; y++) for (let x = 0; x < im.W; x++) { const k = (y * im.W + x) * 4; if (Math.max(im.px[k], im.px[k + 1], im.px[k + 2]) < 24 / 255) continue; const d = field(v.env[0] + x + .5, v.env[1] + y + .5); if (d < near) { near = d; at = [v.env[0] + x, v.env[1] + y]; } if (d < 0) out++; }
edge.sort((a, b) => a - b); writePNG(OUT, { W, H, px: o }, false); console.log(`${ST}: chamfer median ${edge[edge.length >> 1].toFixed(2)}, p95 ${edge[Math.floor(edge.length * .95)].toFixed(2)}, max ${edge[edge.length - 1].toFixed(2)}; closest mark ${near.toFixed(1)} px inside the edge at ${at}, ${out} px outside`);
