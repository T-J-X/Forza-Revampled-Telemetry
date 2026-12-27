import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = t.replace(a, () => b); };
rep("q += K.compact ? 2 : 1) {\n    if (K.compact", "q += K.compact ? (top > 10 ? 3 : 2) : 1) {\n    if (K.compact");
rep("sw = K.compact ? 6 : top > 10 ? 3.1 : 1.9;", "sw = K.compact ? 6.8 : top > 10 ? 3.1 : 1.9;");
// compact: the closed ring keeps its light to itself, so the zero beside it stays clear
rep('stroke-width="13" stroke-opacity="0.35" filter="url(#b5)"/><circle r="${K.cap + 5}"', 'stroke-width="${K.compact ? 9 : 13}" stroke-opacity="${K.compact ? 0.22 : 0.35}" filter="url(#b5)"/><circle r="${K.cap + 5}"');
fs.writeFileSync('gen5.mjs', t);
