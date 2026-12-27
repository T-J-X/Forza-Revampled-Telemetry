import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
rep("  s += full(states.find(q => q.id === '02_mid_cruise'), false);\n", "");
rep("s += '<rect width=\"3840\" height=\"2160\" fill=\"#000\"/>';\n  s += T('T50Floodlit board v5: materials'", "s += '<rect width=\"3840\" height=\"2160\" fill=\"#000\"/>' + full(states.find(q => q.id === '02_mid_cruise'), false);\n  s += T('T50Floodlit board v5: materials'");
rep("tag(5, 2046, 1800, 2830, 1800) + tag(6, 1800, 1732, 1010, 1730)", "tag(5, 1996, 1640, 2040, 1420) + tag(6, 1800, 1732, 1700, 1420)");
fs.writeFileSync('gen5.mjs', t);
