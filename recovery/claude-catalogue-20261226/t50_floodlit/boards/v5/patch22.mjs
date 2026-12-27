import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = t.replace(a, () => b); };
// heavier print, not brighter, where the numerals are smallest on the glass
rep("sw: K.compact ? 4 : top > 10 ? 2.2 : 1.9 }); }", "sw: K.compact ? 5.4 : top > 10 ? 3.1 : 1.9 }); }");
fs.writeFileSync('gen5.mjs', t);
