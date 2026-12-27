// Ink widths and stems of the screens' captions and digits, at em 200, so the kit's text can match the board.
import fs from 'node:fs'; import { spawnSync } from 'node:child_process'; import { decode } from './png.mjs'; import os from 'node:os';
const VR = os.homedir().replace(/\\/g, '/') + '/Documents/Dash_Tools/bin/visual-review.exe', E = 200, RH = 260;
const rows = [];
for (const w of [600, 700, 800, 900]) for (const t of ['I', 'MPH', 'KM/H', 'HP', 'KW', 'MAX', '°F', '°C', 'G', 'TYRE STATUS']) rows.push([t, w]);
for (const d of '0123456789') rows.push([d + d, 600], [d, 600]);
const W = 2000, H = rows.length * RH;
const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}"><rect width="${W}" height="${H}" fill="#000"/>` + rows.map(([t, w], i) => `<text x="100" y="${i * RH + 200}" font-family="Jost" font-weight="${w}" font-size="${E}" fill="#fff">${t}</text>`).join('') + '</svg>';
fs.writeFileSync('z_type.svg', svg);
const r = spawnSync(VR, ['render-svg', process.cwd() + '/z_type.svg', '--size', W + 'x' + H, '--out', process.cwd() + '/z_type.png'], { encoding: 'utf8' });
if (r.status) { console.log(r.stderr); process.exit(1); }
const im = decode('z_type.png'), px = (x, y) => im.d[(y * im.w + x) * 4] / 255;
const ink = i => { let x0 = 1e9, x1 = -1; for (let x = 0; x < W; x++) for (let y = i * RH + 5; y < i * RH + RH - 5; y++) if (px(x, y) > 0.5) { x0 = Math.min(x0, x); x1 = Math.max(x1, x + 1); } return [x0, x1]; };
const run = (i, yy) => { let s = 0; for (let x = 0; x < W; x++) s += px(x, i * RH + yy); return s; };
const em = v => (v / E).toFixed(4);
const D = {};
rows.forEach(([t, w], i) => { const [a, b] = ink(i); if (t === 'I') console.log(w, 'stem', em(run(i, 130))); else if (!/^\d+$/.test(t)) console.log(w, t, 'ink', em(b - a), 'left bearing', em(a - 100)); else (D[t[0]] ??= [])[t.length - 1] = [a, b]; });
for (const d of '0123456789') { const [[a, b], [c, e]] = D[d]; console.log('digit', d, 'ink', em(b - a), 'advance', em((e - c) - (b - a)), 'lsb', em(a - 100)); }
