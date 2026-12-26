// node grade.mjs <in.png> <out.png> [knee] [cap] [gain] [x,y,w,h crop in px of the image] [zoom] : beauty pass over black, graded with the dash's shoulder.
import { readPNG, writePNG } from './png.mjs';
const [, , inp, out, knee = '.12', cap = '.35', gain = '1', crop, zoom = '1'] = process.argv; const K = +knee, C = +cap, G = +gain;
const im = readPNG(inp), lin = v => v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4, enc = v => v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055;
const [cx, cy, cw, ch] = crop ? crop.split(',').map(Number) : [0, 0, im.W, im.H], z = +zoom, W = Math.round(cw * z), H = Math.round(ch * z), o = new Float32Array(W * H * 4), ys = [];
const px = (x, y) => { x = Math.max(0, Math.min(im.W - 1, x)); y = Math.max(0, Math.min(im.H - 1, y)); const i = (y * im.W + x) * 4, a = im.px[i + 3]; let r = lin(im.px[i]) * G * a, g = lin(im.px[i + 1]) * G * a, b = lin(im.px[i + 2]) * G * a; const Y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
  if (Y > K) { const t = (K + (C - K) * (1 - Math.exp(-(Y - K) / (C - K)))) / Y; r *= t; g *= t; b *= t; } return [r, g, b]; };
for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) { const sx = cx + (x + .5) / z - .5, sy = cy + (y + .5) / z - .5, x0 = Math.floor(sx), y0 = Math.floor(sy), fx = sx - x0, fy = sy - y0, p = [px(x0, y0), px(x0 + 1, y0), px(x0, y0 + 1), px(x0 + 1, y0 + 1)], i = (y * W + x) * 4; let Y = 0;
  for (let c = 0; c < 3; c++) { const v = (p[0][c] * (1 - fx) + p[1][c] * fx) * (1 - fy) + (p[2][c] * (1 - fx) + p[3][c] * fx) * fy; o[i + c] = enc(Math.min(1, v)); Y += v * [.2126, .7152, .0722][c]; } o[i + 3] = 1; if (Y > 0.002) ys.push(Y); }
writePNG(out, { W, H, px: o }, true); ys.sort((a, b) => a - b); const q = f => ys[Math.floor((ys.length - 1) * f)].toFixed(3); console.log(`${W}x${H} lit ${ys.length} px: p50 ${q(.5)} p90 ${q(.9)} p95 ${q(.95)} p99 ${q(.99)} max ${q(1)}`);
