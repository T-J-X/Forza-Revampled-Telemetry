import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
// Lead · Design 2026-12-22: everything inside x 1176 to 2664, that is 744 from the centre. Points beyond 500 move in by 5.5 %
const X = x => x > 500 ? Math.round((500 + (x - 500) * 0.943) * 10) / 10 : x;
for (const n of ['BROW', 'CREST', 'UNDER', 'ROOF', 'FRAME', 'VENT']) {
  const re = new RegExp(`^const ${n} = '(.*)';$`, 'm'), m = t.match(re); if (!m) throw new Error('no ' + n);
  let axis = 0; const out = m[1].split(' ').map(w => { const q = w.match(/^([A-Z]?)(-?[\d.]+)?$/); if (!q) throw new Error(n + ' ' + w); if (q[2] === undefined) return w; const v = axis++ % 2 === 0 ? X(+q[2]) : +q[2]; return q[1] + v; }).join(' ');
  t = t.replace(re, () => `const ${n} = '${out}';`);
}
rep('const CAPS = [[698, 25], [723, 115], [706, 205]]', 'const CAPS = [[691, 25], [713, 115], [698, 205]]');
rep("L738 270 Q754 270 752 283 L748 298 Q744 311 730 311", "L727 270 Q743 270 741 283 L737 298 Q733 311 719 311");
rep('M236 282.4 H744', 'M236 282.4 H733'); rep('M241 292.4 H741', 'M241 292.4 H730');
rep('M232 -62 L640 -62 Q650 -60 650 -48 L650 -44 Q650 -36 640 -36 L232 -36 Z', 'M232 -62 L632 -62 Q642 -60 642 -48 L642 -44 Q642 -36 632 -36 L232 -36 Z'); rep('M240 -61.4 H636', 'M240 -61.4 H628');
rep('M258 -64.4 H600 Q609 -65 606 -74', 'M258 -64.4 H594.5 Q603 -65 600 -74');
rep('522 + r * Math.cos(w + q)', '519 + r * Math.cos(w + q)');
fs.writeFileSync('gen5.mjs', t);
