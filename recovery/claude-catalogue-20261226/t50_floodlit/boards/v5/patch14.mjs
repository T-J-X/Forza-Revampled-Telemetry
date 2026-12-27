import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
rep('<rect x="180" y="-210" width="440" height="160"', '<rect x="180" y="-210" width="490" height="160"', true);
const a = t.indexOf("    ['Suede, black',"), b = t.indexOf("    ['Aluminium, bead blasted',");
t = t.slice(0, a) + `    ['Suede', 'Black on the hood underside, the car\\'s blue on the lower dash with one stitched seam', 'Base 0.012 black, 0.010 / 0.028 / 0.075 blue, roughness 0.95. Nap 2 to 4 px, brushed both ways', 'ComfyUI: one seamless 4096 px master for both, then Blender', c => \`<rect width="400" height="250" fill="#14181F"/><rect y="132" width="400" height="118" fill="#122A54"/><rect width="400" height="250" fill="#fff" filter="url(#nap)" opacity="0.08"/><rect width="400" height="250" fill="#fff" filter="url(#suede)" opacity="0.30"/><rect width="400" height="250" fill="url(#mk)"/><path d="M0 132 H400" stroke="#000" stroke-width="4"/><path d="M0 154 H400" stroke="#6F93C6" stroke-width="2.4" stroke-dasharray="11 7"/>\`],
    ['Leather, navy nappa', 'Both brows; it gathers on the inside of the bend', 'Base 0.020 / 0.027 / 0.045, roughness 0.50. Grain 1 to 2 px, almost smooth', 'Hero library leather, then Blender', c => \`<rect width="400" height="250" fill="#2B3850"/><rect width="400" height="250" fill="#fff" filter="url(#grainD)" opacity="0.18"/><rect width="400" height="250" fill="#fff" filter="url(#grainL)" opacity="0.07"/><rect width="400" height="250" fill="url(#mk)"/>\`],
` + t.slice(b);
rep("tag(1, 1580, 1676, 1010, 1500) + tag(2, 1330, 1640, 1010, 1620) + tag(3, 1236, 1840, 1010, 1840)", "tag(1, 1440, 1606, 1010, 1480) + tag(1, 1330, 2076, 1010, 2070) + tag(2, 1230, 1640, 1010, 1640) + tag(3, 1236, 1840, 1010, 1850)");
rep("tag(5, 1996, 1640, 2040, 1420)", "tag(5, 1996, 1640, 2040, 1430)"); rep("tag(6, 1800, 1732, 1700, 1420)", "tag(6, 1800, 1732, 1700, 1430)"); rep("tag(4, 2092, 1592, 2830, 1500)", "tag(4, 2068, 1572, 2830, 1480)");
fs.writeFileSync('gen5.mjs', t);
