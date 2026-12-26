import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = t.replace(a, () => b); };
rep('stroke-opacity="${K.compact ? 0.66 : 0.62}"', 'stroke-opacity="${K.compact ? 0.84 : top > 10 ? 0.78 : 0.62}"');
rep("const cap = K.compact ? 42 : top > 10 ? 20.5 : NUM_CAP", "const cap = K.compact ? 42 : top > 10 ? 21.5 : NUM_CAP");
// swatch 5: show the face and its streaks, not the gear
rep('<g transform="translate(30,20) scale(1.55)">${pod(st, L, 9)}</g>', '<g transform="translate(-60,110) scale(1.55)">${pod(st, L, 9)}</g>');
fs.writeFileSync('gen5.mjs', t);
