import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = t.replace(a, () => b); };
// Lead · Design 2026-12-22 07:25: the 12 o'clock lamp is dark until the limiter; the amber flood, the closed ring and the gear say "shift".
// On the limiter it strobes 10 Hz white-hot; its dark half keeps a fifth of the light (instrument-motion).
rep("const lit = L.lim ? L.on : L.sh, warm = !L.lim && !L.sh ? L.t : 0;", "const lit = L.lim && L.on, rest = L.lim ? '#7C7974' : '#15181C';");
rep("${lit ? (L.lim ? '#FFF6E8' : '#FF9A4A') : mix('#15181C', '#8A3A12', warm)}", "${lit ? '#FFF6E8' : rest}");
rep("fill=\"${L.lim ? '#FFFFFF' : '#FFE0BC'}\" filter=\"url(#b1)\"/>`;\n  else s +=", "fill=\"#FFFFFF\" filter=\"url(#b1)\"/>`;\n  else if (!L.lim) s +=");
fs.writeFileSync('gen5.mjs', t);
