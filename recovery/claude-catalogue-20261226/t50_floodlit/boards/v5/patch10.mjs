import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
rep('filter="url(#nap)" opacity="0.30"/>', 'filter="url(#nap)" opacity="0.10"/>');
rep('filter="url(#suede)" opacity="0.24"/>', 'filter="url(#suede)" opacity="0.34"/>');
rep('<rect width="3840" height="2160" fill="#07090C"/>', '<rect width="3840" height="2160" fill="#000"/>');
rep(`+ T(m[3], 440, 210, 29, { ...F, w: 500, c: '#7FB2E6' }) + '</g>'; });
  return s;`, `+ T(m[3], 440, 210, 29, { ...F, w: 500, c: '#7FB2E6' }) + '</g>'; });
  s += full(states.find(q => q.id === '02_mid_cruise'), false);
  // numbered leaders from each part to its swatch number
  const tag = (n, x, y, tx, ty) => \`<path d="M\${x} \${y} L\${tx} \${ty}" stroke="#7FB2E6" stroke-width="2.4" fill="none"/><circle cx="\${x}" cy="\${y}" r="6" fill="#7FB2E6"/><circle cx="\${tx}" cy="\${ty}" r="30" fill="#0B1220" stroke="#7FB2E6" stroke-width="2.4"/>\` + T(String(n), tx, ty + 13, 36, { font: 'Jost', w: 700, c: '#F1F4F7', a: 'middle' });
  s += tag(1, 1580, 1676, 1010, 1500) + tag(2, 1330, 1640, 1010, 1620) + tag(3, 1236, 1840, 1010, 1840) + tag(4, 2092, 1592, 2830, 1500) + tag(5, 2046, 1800, 2830, 1800) + tag(6, 1800, 1732, 1010, 1730);
  return s;`);
fs.writeFileSync('gen5.mjs', t);
