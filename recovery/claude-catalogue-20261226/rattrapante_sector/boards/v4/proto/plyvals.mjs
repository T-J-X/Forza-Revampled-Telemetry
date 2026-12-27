import fs from 'node:fs'; import * as Q from './ply2.mjs'; const q = { ...Q.P, ...JSON.parse(fs.readFileSync(process.argv[2], 'utf8')) };
for (const [x, y] of [[0, 100], [-300, 150], [212.5, 131.25], [-120.5, 118.5], [330, 201]]) { const p = Q.ply(x, y, q); console.log(`            ([${x.toFixed(2)}, ${y.toFixed(2)}], [${p.tone.toFixed(4)}, ${p.a.toFixed(4)}, ${Q.lum(x, y, q).toFixed(4)}]),`); }
