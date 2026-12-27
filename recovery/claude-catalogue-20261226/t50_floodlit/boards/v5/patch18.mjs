import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
rep("T('PEAK', rx - 136, 167, 27,", "T('MAX', rx - 136, 167, 29,");
// a thousand mark that falls inside the red zone gives way to it
rep("  for (let q = 0; q <= top; q++) {\n    const a = A(q), flank", "  for (let q = 0; q <= top; q++) {\n    if (A(q) > A(st.shift / 1000) - 4.6 && A(q) < A(st.lim / 1000) + 4.6) continue;\n    const a = A(q), flank");
rep("if (K.compact) s += '<g clip-path=\"url(#faceC)\"><circle r=\"158\" fill=\"none\" stroke=\"#000\" stroke-width=\"50\" stroke-opacity=\"0.46\" filter=\"url(#b5)\"/></g>';", "if (K.compact || top > 10) s += `<g clip-path=\"url(#faceC)\"><circle r=\"${K.compact ? 158 : 171}\" fill=\"none\" stroke=\"#000\" stroke-width=\"${K.compact ? 50 : 26}\" stroke-opacity=\"${K.compact ? 0.46 : 0.42}\" filter=\"url(#b5)\"/></g>`;");
fs.writeFileSync('gen5.mjs', t);
