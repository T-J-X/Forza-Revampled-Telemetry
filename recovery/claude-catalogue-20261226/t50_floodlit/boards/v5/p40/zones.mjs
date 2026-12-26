// zones.mjs <state> full|gtr: glance zones for every numeral, from where gen5 drew it, plus 8 px of its own ground at 4K in both layouts (less than that sees only the figure's own blur)
import fs from 'node:fs';
const [s, how] = process.argv.slice(2), z = JSON.parse(fs.readFileSync('check/zones.json', 'utf8'))[(how === 'gtr' ? 'c_' : '') + s], k = how === 'gtr' ? 526 / 1200 : 1, cx = 1920, cy = how === 'gtr' ? 1500 + 270 * k : 1785, pad = 8;
console.log(Object.entries(z).map(([q, [x, y, w, h]]) => '--zone n' + q + ':' + [cx + x * k - w * k / 2 - pad, cy + y * k - h * k / 2 - pad, w * k + 2 * pad, h * k + 2 * pad].map(v => Math.round(v)).join(',') + ':2.5').join(' '));
