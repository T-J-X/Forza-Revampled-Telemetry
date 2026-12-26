// node handkeys.mjs <pictures dir> <cockpit|hood> <out.png> [name=hand] : every key of a tall sprite at 4x beside each other, and its luminance across the blade
import { readPNG, writePNG } from './png.mjs'; const [, , D, tag, OUT, name = 'hand'] = process.argv, lin = c => c <= .04045 ? c / 12.92 : ((c + .055) / 1.055) ** 2.4;
const ims = []; for (let k = 0; k < 5; k++) try { ims.push(readPNG(`${D}/${name}_${tag}_k${k}.png`)); } catch { }
const Z = 4, H = Math.min(200, ims[0].H), y0 = 20, W = ims.reduce((s, i) => s + i.W * Z + 24, 24), px = new Float32Array(W * H * Z * 4); for (let i = 3; i < px.length; i += 4) px[i] = 1; let x0 = 24;
ims.forEach((im, k) => { for (let y = 0; y < H * Z; y++) for (let x = 0; x < im.W * Z; x++) { const s = ((y0 + Math.floor(y / Z)) * im.W + Math.floor(x / Z)) * 4, d = (y * W + x0 + x) * 4, a = im.px[s + 3]; for (let c = 0; c < 3; c++) px[d + c] = im.px[s + c] * a; } x0 += im.W * Z + 24;
  for (const y of [60, 140]) { const row = []; for (let x = 0; x < im.W; x++) { const s = (y * im.W + x) * 4; row.push(im.px[s + 3] > .5 ? (.2126 * lin(im.px[s]) + .7152 * lin(im.px[s + 1]) + .0722 * lin(im.px[s + 2])).toFixed(2).slice(1) : '--'); } console.log(`k${k} y${y}`, row.join(' ')); } });
writePNG(OUT, { W, H: H * Z, px }, false);
