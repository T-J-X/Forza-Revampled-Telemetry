import * as G from './geo4.mjs';
for (const d of [-3, 0, 3]) { const L = G.caseLine(d, 4000); const x = L.map(p => p[0]), y = L.map(p => p[1]); console.log(d, Math.min(...x).toFixed(2), Math.min(...y).toFixed(2), Math.max(...x).toFixed(2), Math.max(...y).toFixed(2)); }
