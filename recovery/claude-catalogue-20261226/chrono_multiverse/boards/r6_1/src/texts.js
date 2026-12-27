// native text layout of r6.1 for Penpot
const fs = require('fs'), { VIEWS, xrpm } = require('./trace2.js'); const L = '#797B7F', out = process.argv[2];
const S = { '01_idle': ['cockpit', 'N', '0'], '02_mid_cruise': ['cockpit', '4', '118'], '03_build_up': ['cockpit', '3', '87'], '04_shift': ['cockpit', '3', '97'], '05_limiter_on': ['cockpit', '3', '99'], '06_limiter_off': ['cockpit', '3', '99'], '07_hood_cruise': ['hood', '4', '118'], '08_hood_shift': ['hood', '3', '97'], '09_hood_limiter_on': ['hood', '3', '99'] };
const all = {};
for (const [k, [v, g, sp]] of Object.entries(S)) { const V = VIEWS[v], h = v === 'hood', t = [];
  for (let i = 1; i <= 8; i++) { const x = xrpm(V, i * 1000); t.push({ id: 'num' + i, text: String(i), x, y: V.arc.y(x) + 66, size: 48, w: '800', fill: L, anchor: 'middle' }); }
  t.push({ id: 'unit', text: '×1000 r/min', x: h ? 1206 : 1300, y: h ? 1776 : 1786, size: 30, w: '800', fill: L, anchor: 'start' });
  t.push({ id: 'gear', text: g, x: 1920, y: h ? 1898 : 1930, size: h ? 218 : 286, w: '800', fill: '#F4F6FA', anchor: 'middle', key: 7 });
  t.push({ id: 'speed', text: sp, x: h ? 2200 : 1912, y: h ? 1898 : 2072, size: h ? 132 : 143, w: '300', fill: '#F2F4F8', anchor: 'middle' });
  t.push({ id: 'mph', text: 'MPH', x: 0, y: h ? 1896 : 2070, size: 35, w: '800', fill: L, anchor: 'after' });
  t.push({ id: 'slip', text: 'SLIP', x: h ? 2525 : 2330, y: h ? 1920 : 2074, size: 35, w: '800', fill: L, anchor: 'middle' }); all[k] = { view: v, t }; }
fs.writeFileSync(out + '/r6_1_text.json', JSON.stringify(all)); console.log(Object.keys(all).length, 'states');
