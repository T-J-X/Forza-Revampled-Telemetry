import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
rep("T('MPH', sx, 104, 30, { ...J, w: 800, c: CAPT, ls: 3 })", "T('MPH', sx, 105, 32, { ...J, w: 900, c: CAPT, ls: 2 })");
rep("T('°F', cx - 73, cy + 8, 23, { ...J, w: 700, c: CAPT }) + T('°F', cx + 73, cy + 8, 23, { ...J, w: 700, c: CAPT })", "T('°F', cx - 73, cy + 10.5, 31, { ...J, w: 800, c: CAPT }) + T('°F', cx + 73, cy + 10.5, 31, { ...J, w: 800, c: CAPT })");
rep("T('TYRE STATUS', cx, 237, 20, { ...J, w: 700, c: CAPT, ls: 0.6 })", "T('TYRE STATUS', cx, 239, 28, { ...J, w: 800, c: CAPT, ls: 0.6 })");
rep("T('PEAK', rx - 126, 165, 20, { ...J, w: 700, c: CAPT, a: 'start' })", "T('PEAK', rx - 126, 167, 27, { ...J, w: 800, c: CAPT, a: 'start' })");
rep("T('G', 16, 84, 24, { ...J, w: 700, c: CAPT, a: 'start' })", "T('G', 16, 84, 27, { ...J, w: 800, c: CAPT, a: 'start' })");
fs.writeFileSync('gen5.mjs', t);
