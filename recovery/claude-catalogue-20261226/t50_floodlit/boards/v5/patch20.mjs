import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = t.replace(a, () => b); };
rep("T('MAX', rx - 136, 167, 29, { ...J, w: 900, c: CAPT, a: 'start' })", "T('MAX', rx - 138, 167, 28, { ...J, w: 900, c: CAPT, a: 'start', ls: -0.5 })");
rep('stroke-width="${K.compact ? 50 : 26}" stroke-opacity="${K.compact ? 0.46 : 0.42}"', 'stroke-width="${K.compact ? 54 : 30}" stroke-opacity="${K.compact ? 0.66 : 0.62}"');
fs.writeFileSync('gen5.mjs', t);
