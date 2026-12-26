// Stacks pictures of one width: node sidebyside.mjs <out.png> <a.png> <b.png> ... (GAIN brightens all of them alike)
import { readPng } from './pngin.mjs'; import { savePng } from './png.mjs';
const [out, ...src] = process.argv.slice(2), G = +(process.env.GAIN || 1), im = src.map(readPng), across = process.env.ACROSS, gap = 12;
const w = across ? im.reduce((s, i) => s + i.w + gap, -gap) : Math.max(...im.map((i) => i.w)), h = across ? Math.max(...im.map((i) => i.h)) : im.reduce((s, i) => s + i.h + gap, -gap), o = new Float32Array(w * h * 3).fill(0.02);
let at = 0; for (const i of im) { for (let y = 0; y < i.h; y++) for (let x = 0; x < i.w; x++) { const X = across ? at + x : x, Y = across ? y : at + y; for (let c = 0; c < 3; c++) o[(Y * w + X) * 3 + c] = i.lin[(y * i.w + x) * 3 + c] * G; } at += (across ? i.w : i.h) + gap; }
savePng(out, w, h, o);
